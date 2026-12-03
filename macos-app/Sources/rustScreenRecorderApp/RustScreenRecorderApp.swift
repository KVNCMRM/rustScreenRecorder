import SwiftUI

@main
struct RustScreenRecorderApp: App {
    @NSApplicationDelegateAdaptor(AppDelegate.self) private var appDelegate
    @StateObject private var recorder = Recorder()

    var body: some Scene {
        WindowGroup {
            ContentView(recorder: recorder)
                .onAppear { appDelegate.recorder = recorder }
        }
        .windowResizability(.contentSize)
    }
}
