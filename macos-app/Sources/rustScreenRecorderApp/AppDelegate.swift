import AppKit

/// Ensures a running recording is stopped before the app quits, so the
/// ffmpeg child process is never orphaned by closing the last window.
final class AppDelegate: NSObject, NSApplicationDelegate {
    var recorder: Recorder?

    func applicationShouldTerminateAfterLastWindowClosed(_ sender: NSApplication) -> Bool {
        true
    }

    /// A restored recording UI would be meaningless (its ffmpeg process from
    /// the previous run is long gone), so disable macOS's window/state
    /// restoration rather than let it replay stale status text.
    func applicationSupportsSecureRestorableState(_ app: NSApplication) -> Bool {
        false
    }

    func applicationWillTerminate(_ notification: Notification) {
        recorder?.stopForTermination()
    }
}
