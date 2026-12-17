// Draws the app icon:  swift scripts/make_icon.swift assets
import AppKit

func render(_ px: Int) -> Data {
    let rep = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: px, pixelsHigh: px, bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    NSGraphicsContext.saveGraphicsState()
    NSGraphicsContext.current = NSGraphicsContext(bitmapImageRep: rep)
    let t = NSAffineTransform()
    t.scale(by: CGFloat(px) / 1024)
    t.concat()
    func color(_ hex: Int, _ a: CGFloat = 1) -> NSColor {
        NSColor(srgbRed: CGFloat((hex >> 16) & 255) / 255, green: CGFloat((hex >> 8) & 255) / 255, blue: CGFloat(hex & 255) / 255, alpha: a)
    }
    func rounded(_ r: NSRect, _ rad: CGFloat) -> NSBezierPath { NSBezierPath(roundedRect: r, xRadius: rad, yRadius: rad) }
    func shadowed(_ blur: CGFloat, _ dy: CGFloat, _ a: CGFloat, _ draw: () -> Void) {
        NSGraphicsContext.saveGraphicsState()
        let s = NSShadow()
        s.shadowBlurRadius = blur * CGFloat(px) / 1024
        s.shadowOffset = NSSize(width: 0, height: -dy * CGFloat(px) / 1024)
        s.shadowColor = NSColor.black.withAlphaComponent(a)
        s.set()
        draw()
        NSGraphicsContext.restoreGraphicsState()
    }
    // Rounded square on the macOS icon grid.
    let tile = rounded(NSRect(x: 100, y: 100, width: 824, height: 824), 186)
    shadowed(28, 14, 0.3) { color(0x6D3BD1).setFill(); tile.fill() }
    NSGradient(starting: color(0x9B6BF2), ending: color(0x5522B8))!.draw(in: tile, angle: -90)
    // Section tabs peeking out on the right.
    for (i, c) in [0xFFB340, 0x34C7A0, 0xFF6B7A].enumerated() {
        color(c).setFill()
        rounded(NSRect(x: 680, y: 640 - CGFloat(i) * 150, width: 116, height: 120), 30).fill()
    }
    // The sheet of paper.
    let sheet = rounded(NSRect(x: 250, y: 212, width: 480, height: 600), 46)
    shadowed(40, 20, 0.35) { NSColor.white.setFill(); sheet.fill() }
    color(0x5522B8).setFill()
    rounded(NSRect(x: 320, y: 694, width: 250, height: 42), 21).fill()
    color(0xC9D8F0).setFill()
    for (i, w) in [340, 300, 340].enumerated() {
        rounded(NSRect(x: 320, y: 608 - CGFloat(i) * 70, width: CGFloat(w), height: 20), 10).fill()
    }
    // A handwritten root sign: notes and formulas.
    let p = NSBezierPath()
    p.lineWidth = 30
    p.lineCapStyle = .round
    p.lineJoinStyle = .round
    p.move(to: NSPoint(x: 322, y: 350))
    p.line(to: NSPoint(x: 355, y: 366))
    p.line(to: NSPoint(x: 398, y: 278))
    p.line(to: NSPoint(x: 462, y: 408))
    p.line(to: NSPoint(x: 640, y: 408))
    color(0x1D1D1F).setStroke()
    p.stroke()
    let x = NSAttributedString(string: "x", attributes: [.font: NSFont(name: "Times New Roman Italic", size: 150) ?? NSFont.systemFont(ofSize: 140), .foregroundColor: color(0x1D1D1F)])
    x.draw(at: NSPoint(x: 505, y: 250))
    NSGraphicsContext.restoreGraphicsState()
    return rep.representation(using: .png, properties: [:])!
}

let out = URL(fileURLWithPath: CommandLine.arguments[1])
try! render(512).write(to: out.appendingPathComponent("icon.png"))
let set = out.appendingPathComponent("AppIcon.iconset")
try! FileManager.default.createDirectory(at: set, withIntermediateDirectories: true)
for s in [16, 32, 128, 256, 512] {
    try! render(s).write(to: set.appendingPathComponent("icon_\(s)x\(s).png"))
    try! render(s * 2).write(to: set.appendingPathComponent("icon_\(s)x\(s)@2x.png"))
}
