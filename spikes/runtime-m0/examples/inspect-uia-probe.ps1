# SPDX-License-Identifier: MPL-2.0
param([Parameter(Mandatory)][string]$Exe, [switch]$RequireOffscreen, [switch]$ObserveChanges, [switch]$VerifyTransitions)

$ErrorActionPreference = 'Stop'
if ($VerifyTransitions) { $RequireOffscreen = $ObserveChanges = $true }
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class ProbeWindow {
    [DllImport("user32.dll", CharSet=CharSet.Unicode)]
    private static extern IntPtr FindWindow(string windowClass, string title);
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out int process);
    public static IntPtr Find() { return FindWindow(null, "AccessKit UIA probe"); }
}
'@

if ($ObserveChanges) {
    if (!$RequireOffscreen) { throw 'ObserveChanges requires RequireOffscreen' }
    Add-Type -ReferencedAssemblies UIAutomationClient, UIAutomationTypes -Path (Join-Path $PSScriptRoot 'uia-events.cs')
}

$log = [IO.Path]::GetTempFileName()
$arguments = @{ FilePath = (Resolve-Path -LiteralPath $Exe).Path; PassThru = $true; WindowStyle = 'Hidden'; RedirectStandardOutput = $log }
if ($VerifyTransitions) { $arguments.ArgumentList = '--transitions' }
$process = Start-Process @arguments
try {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 8) {
        if ($process.HasExited) { throw "Probe exited with $($process.ExitCode)" }
        $handle = [ProbeWindow]::Find()
        $ownerId = 0
        if ($handle -ne [IntPtr]::Zero) {
            [void][ProbeWindow]::GetWindowThreadProcessId($handle, [ref]$ownerId)
        }
        if ($ownerId -eq $process.Id) {
            $root = [Windows.Automation.AutomationElement]::FromHandle($handle)
            $nodes = $root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
            if ($nodes.Count -ge 7) { break }
        }
        Start-Sleep -Milliseconds 50
    }
    if (!$nodes -or $nodes.Count -lt 7) { throw 'UIA tree did not activate' }
    $edits = @($nodes | Where-Object { $_.Current.ControlType -eq [Windows.Automation.ControlType]::Edit })
    $named = @($edits | Where-Object { $_.Current.Name -ceq 'Username' })
    $placeholder = @($edits | Where-Object { $_.Current.Name -eq '' -and $_.Current.HelpText -ceq 'Placeholder only' })
    if ($named.Count -ne 1 -or $placeholder.Count -ne 1) { throw 'Expected distinct associated-name and placeholder-only Edit nodes' }
    "name='$($named[0].Current.Name)' (semantic label association)"
    "name='$($placeholder[0].Current.Name)' help='$($placeholder[0].Current.HelpText)' (placeholder only)"
    foreach ($case in @('Fully visible', 'Partially clipped', 'Fully clipped')) {
        $matches = @($nodes | Where-Object { $_.Current.Name -ceq $case })
        if ($matches.Count -ne 1) { throw "Expected one UIA node for $case" }
        $node = $matches[0]
        $property = $node.GetCurrentPropertyValue([Windows.Automation.AutomationElement]::IsOffscreenProperty, $true)
        $provided = ![object]::ReferenceEquals($property, [Windows.Automation.AutomationElement]::NotSupported)
        "case='$case' offscreen=$($node.Current.IsOffscreen) provider_value=$provided bounds=$($node.Current.BoundingRectangle)"
        $expected = !$VerifyTransitions -and $case -eq 'Fully clipped'
        if ($RequireOffscreen -and (!$provided -or $property -isnot [bool] -or $property -ne $expected)) {
            throw "Unexpected raw IsOffscreen for $case"
        }
    }
    $changes = $null
    $subscribed = $false
    try {
        if ($ObserveChanges) {
            $changes = New-Object ProbeChanges
            [Windows.Automation.Automation]::AddAutomationPropertyChangedEventHandler(
                $root, [Windows.Automation.TreeScope]::Descendants, $changes.Handler,
                @([Windows.Automation.AutomationElement]::NameProperty, [Windows.Automation.AutomationElement]::IsOffscreenProperty))
            $subscribed = $true
        }
        if ($VerifyTransitions) {
            $id = $node.GetRuntimeId() -join ','
            $expectedEvents = @("$($id):False>True", "$($id):True>False", "$($id):False>True", "$($id):True>False")
            $states = @($false, $true, $false, $true, $false, $false)
            $counts = @(0, 1, 2, 3, 4, 4)
            $initial = $node.Current.BoundingRectangle
            for ($index = 0; $index -lt $states.Count; $index++) {
                $step = $index + 1
                $node.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
                $timer.Restart()
                do {
                    $actual = $node.GetCurrentPropertyValue([Windows.Automation.AutomationElement]::IsOffscreenProperty, $true)
                    if ($actual -is [bool] -and $actual -eq $states[$index] -and $changes.Offscreen -ge $counts[$index] -and
                       (Select-String -LiteralPath $log -Pattern "^transition $step$" -Quiet)) { break }
                    Start-Sleep -Milliseconds 50
                } while ($timer.Elapsed.TotalSeconds -lt 8)
                if ($timer.Elapsed.TotalSeconds -ge 8) { throw "Transition $step did not reach expected read and event count" }
                if (($node.GetRuntimeId() -join ',') -ne $id) { throw "Transition $step changed UIA identity" }
                $bounds = $node.Current.BoundingRectangle
                if (($step -eq 4 -and $bounds.Left -le $initial.Left) -or ($step -ne 4 -and $bounds -ne $initial)) {
                    throw "Transition $step changed the target full bounds unexpectedly"
                }
                "PASS transition=$step offscreen=$actual event_count=$($changes.Offscreen) stable_id=$id bounds=$bounds"
            }
            # Allow queued unexpected events to arrive before asserting the no-op.
            Start-Sleep -Milliseconds 500
            $observed = $changes.Visibility.ToArray()
            if (($observed -join ';') -cne ($expectedEvents -join ';')) {
                throw "Unexpected UIA notification sequence: $($observed -join ';')"
            }
            "PASS exactly four events for the target, zero duplicate or unaffected-node events"
            Get-Content -LiteralPath $log
            return
        }
        $node.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
        $timer.Restart()
        while ($timer.Elapsed.TotalSeconds -lt 8 -and !(Select-String -LiteralPath $log -Pattern 'action: Click,.*target_node: #8' -Quiet)) {
            Start-Sleep -Milliseconds 50
        }
        if (!(Select-String -LiteralPath $log -Pattern 'action: Click,.*target_node: #8' -Quiet)) { throw 'No clipped-button action' }
        if ($RequireOffscreen) {
            $initialBounds = $node.Current.BoundingRectangle
            $id = $node.GetRuntimeId() -join ','
            foreach ($expected in @($false, $true)) {
                if ($expected) { $node.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke() }
                $timer.Restart()
                do {
                    $actual = $node.GetCurrentPropertyValue([Windows.Automation.AutomationElement]::IsOffscreenProperty, $true)
                    if ($actual -is [bool] -and $actual -eq $expected) { break }
                    Start-Sleep -Milliseconds 50
                } while ($timer.Elapsed.TotalSeconds -lt 8)
                if ($actual -isnot [bool] -or $actual -ne $expected) { throw "No off-screen transition to $expected" }
                if (($node.GetRuntimeId() -join ',') -ne $id -or $node.Current.BoundingRectangle -ne $initialBounds) {
                    throw 'Ancestor-only clipping changed the descendant identity or full bounds'
                }
                "PASS ancestor-only clip update offscreen=$actual stable_id=$id bounds=$initialBounds"
            }
        }
        if ($ObserveChanges) {
            $timer.Restart()
            while ($timer.Elapsed.TotalSeconds -lt 3 -and ($changes.Names -lt 2 -or $changes.Offscreen -lt 2)) {
                Start-Sleep -Milliseconds 50
            }
            "notifications within 3s: ancestor Name=$($changes.Names) descendant IsOffscreen=$($changes.Offscreen)"
        }
        Get-Content -LiteralPath $log
    } finally {
        if ($subscribed) {
            [Windows.Automation.Automation]::RemoveAutomationPropertyChangedEventHandler($root, $changes.Handler)
        }
    }
} finally {
    if (!$process.HasExited) {
        [void]$process.CloseMainWindow()
        if (!$process.WaitForExit(4000)) { $process.Kill() }
    }
    Remove-Item -LiteralPath $log
}
