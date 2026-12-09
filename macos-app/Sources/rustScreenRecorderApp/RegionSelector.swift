import AppKit

/// A capture region in the pixel space ffmpeg's `crop` filter expects:
/// origin top-left, units are the captured frame's actual pixels (not
/// Cocoa points), matching the CLI's `Region` (`--region WxH+X+Y`).
struct ScreenRegion: Equatable {
    var width: Int
    var height: Int
    var x: Int
    var y: Int

    /// The `WIDTHxHEIGHT+X+Y` form the CLI's `--region` flag parses.
    var cliValue: String { "\(width)x\(height)+\(x)+\(y)" }

    var displayLabel: String { "\(width)×\(height)" }
}

enum RegionMath {
    /// Converts a selection rectangle in a screen's own Cocoa point space
    /// (origin bottom-left, y up) into the pixel-space, top-left-origin
    /// rectangle ffmpeg's captured frame uses. Pure so it can be unit
    /// tested without a real NSScreen.
    static func pixelRegion(fromPointRect rect: CGRect, screenHeightInPoints: CGFloat, backingScaleFactor: CGFloat) -> ScreenRegion {
        let flippedY = screenHeightInPoints - rect.maxY
        return ScreenRegion(
            width: Int((rect.width * backingScaleFactor).rounded()),
            height: Int((rect.height * backingScaleFactor).rounded()),
            x: Int((rect.minX * backingScaleFactor).rounded()),
            y: Int((flippedY * backingScaleFactor).rounded())
        )
    }
}

/// Presents a Screenshot.app-style click-and-drag overlay over the main
/// screen and reports the selected region in ffmpeg's pixel space.
/// Cancelled (Escape, or a drag too small to be intentional) reports nil.
@MainActor
enum RegionOverlayWindowController {
    private static var activeWindow: NSWindow?
    private static var activeMonitor: Any?

    static func present(completion: @escaping (ScreenRegion?) -> Void) {
        guard activeWindow == nil, let screen = NSScreen.main else {
            completion(nil)
            return
        }

        let overlayView = RegionOverlaySelectionView(frame: screen.frame)
        overlayView.onFinish = { pointRect in
            dismiss()
            guard let pointRect, pointRect.width >= 4, pointRect.height >= 4 else {
                completion(nil)
                return
            }
            completion(RegionMath.pixelRegion(
                fromPointRect: pointRect,
                screenHeightInPoints: screen.frame.height,
                backingScaleFactor: screen.backingScaleFactor
            ))
        }

        let window = NSWindow(
            contentRect: screen.frame,
            styleMask: [.borderless],
            backing: .buffered,
            defer: false,
            screen: screen
        )
        window.isOpaque = false
        window.backgroundColor = .clear
        window.level = .screenSaver
        window.ignoresMouseEvents = false
        window.contentView = overlayView
        window.makeKeyAndOrderFront(nil)
        NSApp.activate(ignoringOtherApps: true)

        activeWindow = window
        activeMonitor = NSEvent.addLocalMonitorForEvents(matching: .keyDown) { event in
            guard event.keyCode == 53 /* Escape */ else { return event }
            overlayView.cancel()
            return nil
        }
    }

    private static func dismiss() {
        if let activeMonitor {
            NSEvent.removeMonitor(activeMonitor)
        }
        activeMonitor = nil
        activeWindow?.orderOut(nil)
        activeWindow = nil
    }
}

/// The dimmed, drag-to-select surface itself. Kept separate from the
/// window controller so the drag/draw logic has no AppKit-window
/// lifecycle concerns mixed in.
private final class RegionOverlaySelectionView: NSView {
    var onFinish: ((CGRect?) -> Void)?

    private var dragStart: CGPoint?
    private var currentRect: CGRect?

    override var acceptsFirstResponder: Bool { true }

    func cancel() {
        onFinish?(nil)
    }

    override func mouseDown(with event: NSEvent) {
        dragStart = convert(event.locationInWindow, from: nil)
        currentRect = nil
    }

    override func mouseDragged(with event: NSEvent) {
        guard let start = dragStart else { return }
        let point = convert(event.locationInWindow, from: nil)
        currentRect = CGRect(
            x: min(start.x, point.x),
            y: min(start.y, point.y),
            width: abs(point.x - start.x),
            height: abs(point.y - start.y)
        )
        needsDisplay = true
    }

    override func mouseUp(with event: NSEvent) {
        onFinish?(currentRect)
    }

    override func draw(_ dirtyRect: NSRect) {
        NSColor.black.withAlphaComponent(0.35).setFill()
        bounds.fill()

        guard let rect = currentRect else { return }
        NSColor.clear.setFill()
        rect.fill(using: .copy)

        NSColor.white.setStroke()
        let border = NSBezierPath(rect: rect.insetBy(dx: 0.5, dy: 0.5))
        border.lineWidth = 1
        border.stroke()

        let label = "\(Int(rect.width))×\(Int(rect.height))" as NSString
        let attributes: [NSAttributedString.Key: Any] = [
            .font: NSFont.systemFont(ofSize: 12, weight: .medium),
            .foregroundColor: NSColor.white,
        ]
        label.draw(at: CGPoint(x: rect.minX + 4, y: rect.maxY + 4), withAttributes: attributes)
    }
}
