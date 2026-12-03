import SwiftUI
import AppKit

struct ContentView: View {
    @ObservedObject var recorder: Recorder
    @State private var format = "mp4"

    private let formats = ["mp4", "mkv", "webm", "gif"]

    var body: some View {
        VStack(alignment: .leading, spacing: 20) {
            VStack(alignment: .leading, spacing: 2) {
                Text("rustScreenRecorder")
                    .font(.title2.weight(.semibold))
                Text("Ekranınızı veya ortam sesini kaydedin")
                    .font(.subheadline)
                    .foregroundStyle(.secondary)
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
                    recorder.mode == .screen ? recorder.stop() : recorder.start(.screen, format: format)
                } label: {
                    Text(recorder.mode == .screen ? "Durdur" : "Ekranı Kaydet")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.borderedProminent)
                .tint(recorder.mode == .screen ? .red : .accentColor)
                .controlSize(.large)
                .disabled(recorder.isRecording && recorder.mode != .screen)

                Button {
                    recorder.mode == .audio ? recorder.stop() : recorder.start(.audio, format: format)
                } label: {
                    Text(recorder.mode == .audio ? "Durdur" : "Ortam Sesini Kaydet")
                        .frame(maxWidth: .infinity)
                }
                .buttonStyle(.bordered)
                .tint(recorder.mode == .audio ? .red : .primary)
                .controlSize(.large)
                .disabled(recorder.isRecording && recorder.mode != .audio)
            }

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
