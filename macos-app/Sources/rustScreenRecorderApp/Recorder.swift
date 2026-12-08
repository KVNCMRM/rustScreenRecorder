import Foundation

enum RecordingMode {
    case screen
    case audio
}

@MainActor
final class Recorder: ObservableObject {
    @Published var mode: RecordingMode?
    @Published var statusMessage = "Hazır"
    @Published var lastOutputPath: String?
    @Published var audioDevices: [AudioDevice] = []

    private var process: Process?
    private var stdinPipe: Pipe?

    var isRecording: Bool { mode != nil }

    func start(_ mode: RecordingMode, format: String, options: RecordingOptions = .none) {
        guard process == nil else { return }

        let timestamp = Int(Date().timeIntervalSince1970)
        let ext = mode == .audio ? "m4a" : format
        let dir = FileManager.default.urls(for: .moviesDirectory, in: .userDomainMask).first
            ?? FileManager.default.homeDirectoryForCurrentUser
        let output = dir.appendingPathComponent("rustScreenRecorder-\(timestamp).\(ext)").path

        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: Self.resolveBinary())
        proc.arguments = RecordingArguments.build(mode: mode, output: output, format: format, options: options)
        proc.environment = Self.environmentWithHomebrewPath()

        let stdin = Pipe()
        let stderrPipe = Pipe()
        proc.standardInput = stdin
        proc.standardOutput = Pipe()
        proc.standardError = stderrPipe

        // GUI-launched apps don't inherit the shell's PATH, so the CLI child
        // can exit almost instantly (e.g. ffmpeg not found) without Process.run()
        // throwing. By the time terminationHandler fires the process (the pipe's
        // only writer) has exited, so reading to EOF here returns everything
        // it wrote without blocking.
        proc.terminationHandler = { [weak self] finished in
            let data = stderrPipe.fileHandleForReading.readDataToEndOfFile()
            let message = String(data: data, encoding: .utf8)?
                .trimmingCharacters(in: .whitespacesAndNewlines)
            Task { @MainActor [weak self] in
                self?.handleUnexpectedExit(of: finished, stderr: message)
            }
        }

        do {
            try proc.run()
        } catch {
            statusMessage = "Hata: \(error.localizedDescription)"
            return
        }

        process = proc
        stdinPipe = stdin
        self.mode = mode
        lastOutputPath = output
        statusMessage = "Kaydediliyor…"
    }

    /// Called from `terminationHandler` for every exit, including the
    /// expected one `stop()`/`finishedStopping()` already handles. Only acts
    /// when the process is still the one we think is recording and it exited
    /// on its own (e.g. immediately, before ffmpeg could even start).
    private func handleUnexpectedExit(of finished: Process, stderr: String?) {
        guard process === finished, mode != nil else { return }
        process = nil
        stdinPipe = nil
        mode = nil
        if let stderr, !stderr.isEmpty {
            statusMessage = "Hata: \(stderr)"
        } else {
            statusMessage = "Hata: işlem beklenmedik şekilde sonlandı (çıkış kodu \(finished.terminationStatus))"
        }
    }

    /// GUI apps launched via LaunchServices get a minimal PATH (no Homebrew),
    /// so the CLI's own `ffmpeg` lookup can fail silently. Prepend the usual
    /// Homebrew bin directories to whatever PATH we did inherit.
    private static func environmentWithHomebrewPath() -> [String: String] {
        var env = ProcessInfo.processInfo.environment
        let extra = ["/opt/homebrew/bin", "/usr/local/bin"]
        let existing = env["PATH"] ?? "/usr/bin:/bin:/usr/sbin:/sbin"
        env["PATH"] = (extra + [existing]).joined(separator: ":")
        return env
    }

    /// The CLI only reacts to SIGINT (via the `ctrlc` crate) — it never reads
    /// its own stdin — so stopping it means sending that signal, not writing
    /// "q\n" to a pipe it never looks at. On receiving it, the CLI itself
    /// writes "q\n" to ffmpeg's stdin and waits for a clean exit.
    func stop() {
        guard let proc = process else { return }
        proc.interrupt()

        Task.detached { [weak self] in
            proc.waitUntilExit()
            await self?.finishedStopping()
        }
    }

    /// Synchronous emergency stop for app termination: sends the CLI the
    /// same SIGINT its Ctrl+C handler expects, but only waits briefly before
    /// giving up, so quitting the app never hangs waiting on the child.
    func stopForTermination() {
        guard let proc = process else { return }
        proc.interrupt()
        for _ in 0..<20 where proc.isRunning {
            Thread.sleep(forTimeInterval: 0.1)
        }
        if proc.isRunning {
            proc.terminate()
        }
    }

    private func finishedStopping() {
        process = nil
        stdinPipe = nil
        mode = nil
        if let path = lastOutputPath {
            statusMessage = "Kaydedildi: \((path as NSString).lastPathComponent)"
        } else {
            statusMessage = "Hazır"
        }
    }

    /// Populates `audioDevices` from `rustScreenRecorder devices`, so the
    /// Advanced-options microphone picker lists real avfoundation input
    /// devices instead of a hardcoded guess. Best-effort: a failure leaves
    /// the previous (possibly empty) list in place.
    func refreshAudioDevices() {
        let proc = Process()
        proc.executableURL = URL(fileURLWithPath: Self.resolveBinary())
        proc.arguments = ["devices"]
        proc.environment = Self.environmentWithHomebrewPath()
        let stdout = Pipe()
        proc.standardOutput = stdout
        proc.standardError = Pipe()

        do {
            try proc.run()
        } catch {
            return
        }

        Task.detached { [weak self] in
            let data = stdout.fileHandleForReading.readDataToEndOfFile()
            proc.waitUntilExit()
            guard let text = String(data: data, encoding: .utf8) else { return }
            let devices = RecordingArguments.parseAudioDevices(from: text)
            await MainActor.run { self?.audioDevices = devices }
        }
    }

    private static func resolveBinary() -> String {
        let cargoPath = FileManager.default.homeDirectoryForCurrentUser
            .appendingPathComponent(".cargo/bin/rustScreenRecorder").path
        if FileManager.default.isExecutableFile(atPath: cargoPath) {
            return cargoPath
        }
        return "/usr/bin/rustScreenRecorder"
    }
}
