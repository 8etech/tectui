// SPDX-License-Identifier: MPL-2.0

using System.Collections.Concurrent;
using System.Threading;
using System.Windows.Automation;

public class ProbeChanges {
    private int names;
    private int offscreen;
    public int Names { get { return Volatile.Read(ref names); } }
    public int Offscreen { get { return Volatile.Read(ref offscreen); } }
    public readonly ConcurrentQueue<string> Visibility = new ConcurrentQueue<string>();
    public readonly AutomationPropertyChangedEventHandler Handler;

    public ProbeChanges() {
        Handler = (sender, args) => {
            if (args.Property == AutomationElement.NameProperty) {
                Interlocked.Increment(ref names);
            }
            if (args.Property == AutomationElement.IsOffscreenProperty) {
                var element = (AutomationElement)sender;
                Visibility.Enqueue(string.Join(",", element.GetRuntimeId()) + ":" + args.OldValue + ">" + args.NewValue);
                Interlocked.Increment(ref offscreen);
            }
        };
    }
}
