import XCTest
@testable import rustScreenRecorderApp

final class RecordingArgumentsTests: XCTestCase {
    func testScreenModeWithNoOptionsOmitsExtraFlags() {
        let args = RecordingArguments.build(mode: .screen, output: "/tmp/out.mp4", format: "mp4", options: .none)
        XCTAssertEqual(args, ["record", "-o", "/tmp/out.mp4", "--format", "mp4", "-y"])
    }

    func testScreenModeIncludesFpsDurationAndMicrophone() {
        let options = RecordingOptions(fps: 60, durationSeconds: 30, audioDeviceIndex: "0")
        let args = RecordingArguments.build(mode: .screen, output: "/tmp/out.mp4", format: "mp4", options: options)
        XCTAssertEqual(args, [
            "record", "-o", "/tmp/out.mp4", "--format", "mp4", "-y",
            "--fps", "60", "--duration", "30", "--audio", "0",
        ])
    }

    func testAudioModeWithNoOptionsOmitsExtraFlags() {
        let args = RecordingArguments.build(mode: .audio, output: "/tmp/out.m4a", format: "mp4", options: .none)
        XCTAssertEqual(args, ["audio", "-o", "/tmp/out.m4a", "-y"])
    }

    func testAudioModeIncludesDurationAndDevice() {
        let options = RecordingOptions(fps: nil, durationSeconds: 15, audioDeviceIndex: "1")
        let args = RecordingArguments.build(mode: .audio, output: "/tmp/out.m4a", format: "mp4", options: options)
        XCTAssertEqual(args, ["audio", "-o", "/tmp/out.m4a", "-y", "--duration", "15", "--device", "1"])
    }

    func testParseAudioDevicesExtractsIndexAndName() {
        let text = """
        [AVFoundation indev @ 0x1] AVFoundation video devices:
        [AVFoundation indev @ 0x1] [0] FaceTime HD Kamera
        [AVFoundation indev @ 0x1] [2] Capture screen 0
        [AVFoundation indev @ 0x1] AVFoundation audio devices:
        [AVFoundation indev @ 0x1] [0] MacBook Air Mikrofonu
        [AVFoundation indev @ 0x1] [1] OBS Virtual Audio
        [in#0 @ 0x2] Error opening input: Input/output error
        """
        let devices = RecordingArguments.parseAudioDevices(from: text)
        XCTAssertEqual(devices, [
            AudioDevice(index: "0", name: "MacBook Air Mikrofonu"),
            AudioDevice(index: "1", name: "OBS Virtual Audio"),
        ])
    }

    func testParseAudioDevicesReturnsEmptyWithoutAudioSection() {
        let text = "[AVFoundation indev @ 0x1] AVFoundation video devices:\n[AVFoundation indev @ 0x1] [0] Kamera"
        XCTAssertEqual(RecordingArguments.parseAudioDevices(from: text), [])
    }
}
