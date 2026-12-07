# SPDX-License-Identifier: MPL-2.0
param(
    [Parameter(Mandatory)][string]$Exe,
    [Parameter(Mandatory)][string]$EvidenceDirectory,
    [ValidateSet('standalone','hosted')][string[]]$Modes = @('standalone','hosted')
)
$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName UIAutomationClient, UIAutomationTypes, System.Windows.Forms, System.Drawing
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class M0Window {
    [StructLayout(LayoutKind.Sequential)] public struct Rect { public int Left, Top, Right, Bottom; }
    [StructLayout(LayoutKind.Sequential)] public struct Point { public int X, Y; }
    [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
    [DllImport("user32.dll")] public static extern uint GetDpiForWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] public static extern bool GetClientRect(IntPtr hwnd, out Rect rect);
    [DllImport("user32.dll")] public static extern bool ClientToScreen(IntPtr hwnd, ref Point point);
    [DllImport("user32.dll")] public static extern bool MoveWindow(IntPtr hwnd, int x, int y, int w, int h, bool repaint);
    [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr hwnd, IntPtr after, int x, int y, int w, int h, uint flags);
    [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hwnd);
    [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
    [DllImport("user32.dll", CharSet=CharSet.Unicode)] private static extern IntPtr FindWindow(string windowClass, string title);
    public static IntPtr ByTitle(string title) { return FindWindow(null, title); }
    [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hwnd, out int process);
    [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
    [DllImport("user32.dll")] public static extern bool GetCursorPos(out Point point);
    [DllImport("user32.dll")] private static extern IntPtr WindowFromPoint(Point point);
    [DllImport("user32.dll")] private static extern IntPtr GetAncestor(IntPtr handle, uint flag);
    public static IntPtr RootAt(int x, int y) { return GetAncestor(WindowFromPoint(new Point { X = x, Y = y }), 2); }
    [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint x, uint y, uint data, UIntPtr extra);
}
'@
[void][M0Window]::SetProcessDPIAware()
$exePath = (Resolve-Path -LiteralPath $Exe).Path
$evidence = (New-Item -Force -ItemType Directory -Path $EvidenceDirectory).FullName
$automationLog = Join-Path $evidence 'windows-procedure.txt'
[IO.File]::WriteAllText($automationLog, '')
$savedCursor = New-Object M0Window+Point
[void][M0Window]::GetCursorPos([ref]$savedCursor)
$fixture = 'TectUI e' + [char]0x301 + ' ' + [char]::ConvertFromUtf32(0x1F469) + [char]0x200D + [char]::ConvertFromUtf32(0x1F4BB)
$fixtureHex = [BitConverter]::ToString([Text.Encoding]::UTF8.GetBytes($fixture)).Replace('-', '').ToLowerInvariant()
$savedClipboard = [Windows.Forms.Clipboard]::GetDataObject()

function Note([string]$Message) {
    Write-Host $Message
    [IO.File]::AppendAllText($automationLog, $Message + [Environment]::NewLine)
}

function Wait-Observation([string]$Description, [scriptblock]$Probe, [int]$PollMilliseconds = 50) {
    $timer = [Diagnostics.Stopwatch]::StartNew()
    while ($timer.Elapsed.TotalSeconds -lt 8) {
        $result = & $Probe
        if ($result) { return $result }
        Start-Sleep -Milliseconds $PollMilliseconds
    }
    throw "Timed out waiting for $Description"
}

function Check([bool]$Condition, [string]$Description) {
    if (!$Condition) { throw $Description }
    Note "PASS $Description"
}

function Find-Control($Root, [string]$Name, $Type = $null) {
    $all = $Root.FindAll([Windows.Automation.TreeScope]::Descendants, [Windows.Automation.Condition]::TrueCondition)
    foreach ($node in $all) {
        if ((!$Name -or $node.Current.Name -ceq $Name) -and (!$Type -or $node.Current.ControlType -eq $Type)) {
            return $node
        }
    }
}

function Invoke-Control($Element) {
    $Element.GetCurrentPattern([Windows.Automation.InvokePattern]::Pattern).Invoke()
}

function Click-Point($Point, $Window, [string]$Log) {
    [void][M0Window]::SetForegroundWindow($Window)
    Wait-Observation 'fixture covers the target point' { [M0Window]::RootAt([int]$Point.X, [int]$Point.Y) -eq $Window } | Out-Null
    $desktop = [Windows.Forms.SystemInformation]::VirtualScreen
    $absoluteX = [uint32][Math]::Ceiling(($Point.X - $desktop.Left) * 65536 / $desktop.Width)
    $absoluteY = [uint32][Math]::Ceiling(($Point.Y - $desktop.Top) * 65536 / $desktop.Height)
    [M0Window]::mouse_event(0xC001, $absoluteX, $absoluteY, 0, [UIntPtr]::Zero)
    $origin = New-Object M0Window+Point
    [void][M0Window]::ClientToScreen($Window, [ref]$origin)
    Wait-Observation 'native pointer motion is delivered before the click' {
        $last = Select-String -Path $Log -Pattern '^os_pointer_position (\S+) (\S+)$' | Select-Object -Last 1
        if ($last) {
            $match = $last.Matches[0]
            [Math]::Abs([double]$match.Groups[1].Value + $origin.X - $Point.X) -le 6 -and
            [Math]::Abs([double]$match.Groups[2].Value + $origin.Y - $Point.Y) -le 6
        }
    } 10 | Out-Null
    $pressed = @(Select-String -Path $Log -Pattern '^os_pointer_button Pressed Left').Count
    [M0Window]::mouse_event(2, 0, 0, 0, [UIntPtr]::Zero)
    try {
        Wait-Observation 'native pointer down' { @(Select-String -Path $Log -Pattern '^os_pointer_button Pressed Left').Count -gt $pressed } | Out-Null
    } finally {
        [M0Window]::mouse_event(4, 0, 0, 0, [UIntPtr]::Zero)
    }
}

function Key([string]$Keys, $Window) {
    if ([M0Window]::GetForegroundWindow() -ne $Window) {
        throw 'Fixture lost the foreground before keyboard input'
    }
    [Windows.Forms.SendKeys]::SendWait($Keys)
}

function Center($Element) {
    $r = $Element.Current.BoundingRectangle
    [Drawing.Point]::new([int]($r.Left + $r.Width / 2), [int]($r.Top + $r.Height / 2))
}

function Native-Size($Window, [int]$Width, [int]$Height) {
    $outer = New-Object M0Window+Rect
    $inner = New-Object M0Window+Rect
    [void][M0Window]::GetWindowRect($Window, [ref]$outer)
    [void][M0Window]::GetClientRect($Window, [ref]$inner)
    $dpi = [M0Window]::GetDpiForWindow($Window)
    $pw = [int]($Width * $dpi / 96)
    $ph = [int]($Height * $dpi / 96)
    if (![M0Window]::MoveWindow($Window, $outer.Left, $outer.Top, $pw + $outer.Right - $outer.Left - $inner.Right, $ph + $outer.Bottom - $outer.Top - $inner.Bottom, $true)) {
        throw 'MoveWindow failed'
    }
    Note "Requested client ${Width}x${Height} logical, ${pw}x${ph} physical at DPI $dpi"
    return "${pw}x${ph}"
}

function Read-Geometry([string]$Log) {
    $latest = Select-String -Path $Log -Pattern '^geometry ' | Select-Object -Last 1
    if ($latest.Line -match 'viewport=Some\((Rect \{[^}]+\})\).*\("form", (Rect \{[^}]+\})\)') {
        [pscustomobject]@{ Viewport = $Matches[1]; Form = $Matches[2] }
    }
}

function Idle-Sample([string]$Log) {
    $before = @(Get-Content -LiteralPath $Log | Where-Object { $_ -match '^redraw ' }).Count
    $clock = [Diagnostics.Stopwatch]::StartNew()
    Start-Sleep -Seconds 10
    $after = @(Get-Content -LiteralPath $Log | Where-Object { $_ -match '^redraw ' }).Count
    Note "idle elapsed_ms=$($clock.ElapsedMilliseconds) redraw_before=$before redraw_after=$after"
}

function Save-Window($Window, [string]$File) {
    $client = New-Object M0Window+Rect
    $origin = New-Object M0Window+Point
    [void][M0Window]::GetClientRect($Window, [ref]$client)
    [void][M0Window]::ClientToScreen($Window, [ref]$origin)
    $image = [Drawing.Bitmap]::new($client.Right, $client.Bottom)
    $graphics = [Drawing.Graphics]::FromImage($image)
    try {
        $graphics.CopyFromScreen($origin.X, $origin.Y, 0, 0, $image.Size)
        $image.Save($File, [Drawing.Imaging.ImageFormat]::Png)
    } finally {
        $graphics.Dispose()
        $image.Dispose()
    }
}

function Test-Mode([string]$Mode) {
    $log = Join-Path $evidence "$Mode.log"
    $errorLog = Join-Path $evidence "$Mode.stderr.log"
    $process = Start-Process -FilePath $exePath -ArgumentList '--mode', $Mode -PassThru -RedirectStandardOutput $log -RedirectStandardError $errorLog -WindowStyle Hidden
    try {
        $title = if ($Mode -eq 'hosted') { 'TectUI M0 - Hosted' } else { 'TectUI M0 - Standalone' }
        $hwnd = Wait-Observation "$Mode window" {
            $process.Refresh()
            if ($process.HasExited) { throw "$Mode exited $($process.ExitCode). Read $errorLog" }
            $handle = [M0Window]::ByTitle($title)
            if ($handle -ne [IntPtr]::Zero) {
                $ownerProcess = 0
                [void][M0Window]::GetWindowThreadProcessId($handle, [ref]$ownerProcess)
                if ($ownerProcess -eq $process.Id) { $handle }
            }
        }
        [void][M0Window]::SetForegroundWindow($hwnd)
        [void][M0Window]::SetWindowPos($hwnd, [IntPtr](-1), 32, 40, 0, 0, 1)
        $root = [Windows.Automation.AutomationElement]::FromHandle($hwnd)
        Wait-Observation 'first redrawn frame' { Select-String -Path $log -Pattern '^geometry ' -Quiet } | Out-Null
        Note "mode=$Mode dpi=$([M0Window]::GetDpiForWindow($hwnd))"
        Note "UIA root '$($root.Current.Name)' class='$($root.Current.ClassName)' bounds=$($root.Current.BoundingRectangle)"

        if ($Mode -eq 'hosted') {
            $preview = Wait-Observation 'Preview ribbon control' { Find-Control $root 'Preview' }
            Invoke-Control (Find-Control $root 'View')
            Invoke-Control (Find-Control $root 'Toggle zoom')
            Invoke-Control $preview
        } else {
            Native-Size $hwnd 720 480 | Out-Null
        }

        $buttonRole = [Windows.Automation.ControlType]::Button
        $editRole = [Windows.Automation.ControlType]::Edit
        $checkRole = [Windows.Automation.ControlType]::CheckBox
        $connect = Wait-Observation 'Connect native UIA button' { Find-Control $root 'Connect' $buttonRole }
        $edit = Wait-Observation 'native UIA edit' { Find-Control $root '' $editRole }
        $remember = Wait-Observation 'native UIA checkbox' { Find-Control $root 'Remember username' $checkRole }
        Note "UIA edit name='$($edit.Current.Name)' help='$($edit.Current.HelpText)' bounds=$($edit.Current.BoundingRectangle)"
        Note "UIA Connect bounds=$($connect.Current.BoundingRectangle) checkbox='$($remember.Current.Name)'"
        Check $connect.Current.IsEnabled "$Mode UIA Connect is actionable"

        if ($Mode -eq 'hosted') {
            $point = Center $connect
            Invoke-Control (Find-Control $root 'Design')
            Wait-Observation 'Design event' { Select-String -Path $log -Pattern '^mode design' -Quiet } | Out-Null
            Click-Point $point $hwnd $log
            Wait-Observation 'selection by actual pointer' { Select-String -Path $log -Pattern '^design_select .*connect_button' -Quiet } | Out-Null
            Check (!(Select-String -Path $log -Pattern '^connect ' -Quiet)) 'Design pointer does not submit'
            Save-Window $hwnd (Join-Path $evidence 'hosted-design.png')
            Invoke-Control (Find-Control $root 'Preview')
            $connect = Wait-Observation 'Preview Connect' { Find-Control $root 'Connect' $buttonRole }
            $edit = Find-Control $root '' $editRole
            $remember = Find-Control $root 'Remember username' $checkRole
        }
        Idle-Sample $log

        $edit.SetFocus()
        Wait-Observation 'field has native focus' { $edit.Current.HasKeyboardFocus } | Out-Null
        $valuePattern = $edit.GetCurrentPattern([Windows.Automation.ValuePattern]::Pattern)
        $typed = ''
        foreach ($character in 'ascii'.ToCharArray()) {
            $typed += $character
            Key ([string]$character) $hwnd
            Wait-Observation "native keyboard input reaches the editor ($typed)" {
                $valuePattern.Current.Value -ceq $typed
            } | Out-Null
        }
        Key '^a' $hwnd
        [Windows.Forms.Clipboard]::SetText($fixture)
        Key '^v' $hwnd
        Key '^a' $hwnd
        [Windows.Forms.Clipboard]::SetText('M0 copy sentinel')
        Key '^c' $hwnd
        Wait-Observation 'clipboard round trip' { [Windows.Forms.Clipboard]::GetText() -ceq $fixture } | Out-Null
        Note "PASS $Mode Unicode paste, selection, and clipboard copy"
        Key '{TAB}' $hwnd
        Wait-Observation 'Tab to checkbox' { $remember.Current.HasKeyboardFocus } | Out-Null
        Key '+{TAB}' $hwnd
        Wait-Observation 'Shift+Tab returns to edit' { $edit.Current.HasKeyboardFocus } | Out-Null
        Note "PASS $Mode keyboard traversal"
        Invoke-Control $connect
        Wait-Observation 'UIA submits exact Unicode payload' {
            Select-String -Path $log -Pattern "^connect .*count=1 utf8=$fixtureHex " -Quiet
        } | Out-Null
        Wait-Observation 'AccessKit receives native action' { Select-String -Path $log -Pattern '^os_access .*Click' -Quiet } | Out-Null
        Note "PASS $Mode native UIA Invoke dispatch"
        $connect.SetFocus()
        Wait-Observation 'Connect has native focus' { $connect.Current.HasKeyboardFocus } | Out-Null
        Key '{ENTER}' $hwnd
        Wait-Observation 'Enter submits from the focused button' { Select-String -Path $log -Pattern "^connect .*count=2 utf8=$fixtureHex " -Quiet } | Out-Null
        Note "PASS $Mode keyboard activation"
        Click-Point (Center $connect) $hwnd $log
        Wait-Observation 'pointer invokes actual button once' { Select-String -Path $log -Pattern "^connect .*count=3 utf8=$fixtureHex " -Quiet } | Out-Null
        Check (@(Select-String -Path $log -Pattern '^connect ').Count -eq 3) "$Mode pointer, keyboard and UIA submit exactly once each"
        Click-Point (Center $remember) $hwnd $log
        Wait-Observation 'native checkbox event' { Select-String -Path $log -Pattern '^remember true' -Quiet } | Out-Null
        Save-Window $hwnd (Join-Path $evidence "$Mode.png")
        if ($Mode -eq 'hosted') {
            $before = Read-Geometry $log
            $physical = Native-Size $hwnd 850 550
            Wait-Observation 'host client resized' { Select-String -Path $log -Pattern "^physical_resize $physical$" -Quiet } | Out-Null
            $after = Wait-Observation 'resized viewport laid out' {
                $geometry = Read-Geometry $log
                if ($geometry -and $geometry.Viewport -ne $before.Viewport) { $geometry }
            }
            Check ($after.Form -eq $before.Form) 'host resize changes clipping while zoomed form layout stays fixed'
            $clipped = Find-Control $root 'Connect' $buttonRole
            if ($clipped) {
                Note "clipped Connect UIA offscreen=$($clipped.Current.IsOffscreen) bounds=$($clipped.Current.BoundingRectangle)"
            } else {
                Note 'clipped Connect absent from queried UIA descendants'
            }
            Save-Window $hwnd (Join-Path $evidence 'hosted-clipped.png')
            $design = Find-Control $root 'Design'
            Invoke-Control $design
            Wait-Observation 'Design recovers focus' { $design.Current.HasKeyboardFocus } | Out-Null
        }
        Note "PASS $Mode native procedure"
    } finally {
        if (!$process.HasExited -and $hwnd) {
            [void]$process.CloseMainWindow()
        }
        if (!$process.WaitForExit(4000)) { $process.Kill() }
    }
}

try {
    $failures = @()
    foreach ($mode in $Modes) {
        try { Test-Mode $mode }
        catch {
            Note "FAIL $mode $($_.Exception.Message)"
            $failures += $mode
        }
    }
    if ($failures.Count) { throw "Native procedure failed: $($failures -join ', ')" }
} finally {
    [void][M0Window]::SetCursorPos($savedCursor.X, $savedCursor.Y)
    $current = [Windows.Forms.Clipboard]::GetText()
    if ($current -ceq $fixture -or $current -ceq 'M0 copy sentinel') {
        if ($null -eq $savedClipboard) { [Windows.Forms.Clipboard]::Clear() }
        else { [Windows.Forms.Clipboard]::SetDataObject($savedClipboard, $true) }
    }
}
