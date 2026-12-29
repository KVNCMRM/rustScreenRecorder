import SwiftUI
import AppKit

struct ContentView: View {
    @ObservedObject var recorder: Recorder
    @State private var format = "mp4"
    @State private var includeMicrophone = false
    @State private var selectedAudioDeviceIndex: String?
    @State private var fpsChoice: FPSChoice = .automatic
    @State private var durationLimitEnabled = false
    @State private var durationSeconds = 30
    @State private var selectedRegion: ScreenRegion?

    private let formats = ["mp4", "mkv", "webm", "gif"]

    enum FPSChoice: Hashable, CaseIterable {
        case automatic, fifteen, twentyFour, thirty, sixty

        var value: Int? {
            switch self {
            case .automatic: return nil
            case .fifteen: return 15
            case .twentyFour: return 24
            case .thirty: return 30
            case .sixty: return 60
            }
        }

        var label: String {
            switch self {
            case .automatic: return "Otomatik"
            case .fifteen: return "15"
            case .twentyFour: return "24"
            case .thirty: return "30"
            case .sixty: return "60"
            }
        }
    }

    private var currentOptions: RecordingOptions {
        RecordingOptions(
            fps: fpsChoice.value,
            durationSeconds: durationLimitEnabled ? durationSeconds : nil,
            audioDeviceIndex: includeMicrophone ? selectedAudioDeviceIndex : nil,
            region: selectedRegion
        )
    }

    private static let logoImage: NSImage? = {
        guard let url = Bundle.module.url(forResource: "logo", withExtension: "png") else { return nil }
        return NSImage(contentsOf: url)
    }()

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            HStack(alignment: .center, spacing: 10) {
                if let logo = Self.logoImage {
                    Image(nsImage: logo)
                        .resizable()
                        .scaledToFit()
                        .frame(width: 32, height: 32)
                }
                VStack(alignment: .leading, spacing: 2) {
                    Text("rustScreenRecorder")
                        .font(.title2.weight(.semibold))
                    Text("Ekranınızı veya ortam sesini kaydedin")
                        .font(.subheadline)
                        .foregroundStyle(.secondary)
                }
            }

            VStack(alignment: .leading, spacing: 6) {
                Text("FORMAT")
                    .font(.caption.weight(.semibold))
                    .foregroundStyle(.secondary)
                Picker("", selection: $format) {
                    ForEach(formats, id: \.self) { f in
                        Text(f.uppercased()).tag(f)
                    }
                }
                .pickerStyle(.menu)
                .labelsHidden()
                .disabled(recorder.isRecording)
            }

            VStack(spacing: 10) {
                Button {
                    recorder.mode == .screen ? recorder.stop() : recorder.start(.screen, format: format, options: currentOptions)
                } label: {
                    Text(recorder.mode == .screen ? "Durdur" : "Ekranı Kaydet")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .tint(recorder.mode == .screen ? .red : .accentColor)
                .controlSize(.large)
                .disabled(recorder.isRecording && recorder.mode != .screen)

                Button {
                    recorder.mode == .audio ? recorder.stop() : recorder.start(.audio, format: format, options: currentOptions)
                } label: {
                    Text(recorder.mode == .audio ? "Durdur" : "Ortam Sesini Kaydet")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.bordered)
                .tint(recorder.mode == .audio ? .red : .primary)
                .controlSize(.large)
                .disabled(recorder.isRecording && recorder.mode != .audio)
            }

            DisclosureGroup("Gelişmiş Seçenekler") {
                VStack(alignment: .leading, spacing: 12) {
                    VStack(alignment: .leading, spacing: 4) {
                        Toggle("Mikrofonu dahil et", isOn: $includeMicrophone)
                            .disabled(format == "gif")
                        if format == "gif" {
                            Text("GIF formatı ses içermez.")
                                .font(.caption2)
                                .foregroundStyle(.secondary)
                        } else if includeMicrophone {
                            Picker("Mikrofon", selection: $selectedAudioDeviceIndex) {
                                Text("Varsayılan").tag(String?.none)
                                ForEach(recorder.audioDevices) { device in
                                    Text(device.name).tag(Optional(device.index))
                                }
                            }
                            .labelsHidden()
                        }
                    }

                    HStack {
                        Text("Kare hızı")
                        Spacer()
                        Picker("", selection: $fpsChoice) {
                            ForEach(FPSChoice.allCases, id: \.self) { choice in
                                Text(choice.label).tag(choice)
                            }
                        }
                        .labelsHidden()
                        .frame(width: 100)
                    }

                    VStack(alignment: .leading, spacing: 4) {
                        Toggle("Süre sınırı", isOn: $durationLimitEnabled)
                        if durationLimitEnabled {
                            Stepper("\(durationSeconds) sn sonra durdur", value: $durationSeconds, in: 5...3600, step: 5)
                        }
                    }

                    HStack {
                        Text("Kayıt alanı")
                        Spacer()
                        if let region = selectedRegion {
                            Text(region.displayLabel)
                                .foregroundStyle(.secondary)
                            Button {
                                selectedRegion = nil
                            } label: {
                                Image(systemName: "xmark.circle.fill")
                            }
                            .buttonStyle(.borderless)
                        } else {
                            Text("Tüm ekran")
                                .foregroundStyle(.secondary)
                        }
                        Button("Alan Seç…") {
                            RegionOverlayWindowController.present { region in
                                selectedRegion = region
                            }
                        }
                        .buttonStyle(.link)
                    }
                }
                .padding(.top, 8)
                .font(.callout)
            }
            .disabled(recorder.isRecording)
            .onAppear { recorder.refreshAudioDevices() }

            HStack(spacing: 8) {
                Circle()
                    .fill(.red)
                    .frame(width: 8, height: 8)
                    .opacity(recorder.isRecording ? 1 : 0)
                Text(recorder.statusMessage)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                    .lineLimit(1)
            }

            Divider()

            VStack(alignment: .leading, spacing: 4) {
                Text("Son kayıt")
                    .font(.caption2)
                    .foregroundStyle(.secondary)
                Button("Finder'da Göster") {
                    if let path = recorder.lastOutputPath {
                        NSWorkspace.shared.activateFileViewerSelecting([URL(fileURLWithPath: path)])
                    }
                }
                .buttonStyle(.link)
                .disabled(recorder.lastOutputPath == nil)
            }
        }
        .padding(24)
        .frame(width: 360)
    }
}
