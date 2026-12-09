import Foundation

/// An avfoundation audio input device, as listed by `rustScreenRecorder devices`.
struct AudioDevice: Identifiable, Equatable {
    let index: String
    let name: String
    var id: String { index }
}

/// Everything beyond format/mode that `Recorder.start` can pass through to
/// the CLI. Kept as a plain value type so argument construction is testable
/// without spawning a process.
struct RecordingOptions: Equatable {
    var fps: Int?
    var durationSeconds: Int?
    /// avfoundation device index. For `.screen` this adds a mic track
    /// alongside the video (CLI's `--audio`); for `.audio` it picks which
    /// input device to record (CLI's `--device`). `nil` means "CLI default"
    /// for audio-only mode, or "no microphone" for screen mode.
    var audioDeviceIndex: String?
    /// Crop to a sub-rectangle of the screen (CLI's `--region`). Screen
    /// mode only; `nil` records the full display.
    var region: ScreenRegion?

    static let none = RecordingOptions()
}

enum RecordingArguments {
    /// Builds the CLI arguments for one recording run. Pure and
    /// process-free so it can be unit tested directly.
    static func build(mode: RecordingMode, output: String, format: String, options: RecordingOptions) -> [String] {
        switch mode {
        case .screen:
            var args = ["record", "-o", output, "--format", format, "-y"]
            if let fps = options.fps {
                args += ["--fps", String(fps)]
            }
            if let duration = options.durationSeconds {
                args += ["--duration", String(duration)]
            }
            if let device = options.audioDeviceIndex {
                args += ["--audio", device]
            }
            if let region = options.region {
                args += ["--region", region.cliValue]
            }
            return args
        case .audio:
            var args = ["audio", "-o", output, "-y"]
            if let duration = options.durationSeconds {
                args += ["--duration", String(duration)]
            }
            if let device = options.audioDeviceIndex {
                args += ["--device", device]
            }
            return args
        }
    }

    /// Parses the audio-device section out of `rustScreenRecorder devices`'
    /// output (ffmpeg's avfoundation `-list_devices` listing, relayed
    /// verbatim to stdout). Mirrors the Rust side's own bracket-scanning in
    /// `ffmpeg::last_bracketed_number` so both ends read the same format the
    /// same way.
    static func parseAudioDevices(from text: String) -> [AudioDevice] {
        var devices: [AudioDevice] = []
        var inAudioSection = false
        for rawLine in text.split(separator: "\n", omittingEmptySubsequences: true) {
            let line = String(rawLine)
            if line.contains("AVFoundation audio devices:") {
                inAudioSection = true
                continue
            }
            guard inAudioSection else { continue }
            guard let device = parseDeviceLine(line) else { break }
            devices.append(device)
        }
        return devices
    }

    private static func parseDeviceLine(_ line: String) -> AudioDevice? {
        guard let openBracket = line.range(of: "[", options: .backwards) else { return nil }
        guard let closeBracket = line.range(of: "]", range: openBracket.upperBound..<line.endIndex) else { return nil }
        let indexText = line[openBracket.upperBound..<closeBracket.lowerBound]
            .trimmingCharacters(in: .whitespaces)
        guard Int(indexText) != nil else { return nil }
        let name = line[closeBracket.upperBound...].trimmingCharacters(in: .whitespaces)
        guard !name.isEmpty else { return nil }
        return AudioDevice(index: indexText, name: name)
    }
}
