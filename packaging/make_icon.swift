// Draws the app icon on Apple's macOS grid: an 824pt rounded tile on a
// 1024pt canvas with the standard soft shadow, holding a free space gauge
// in the window's palette. Writes a 1024px PNG.
//
//   swift packaging/make_icon.swift <out.png>

import AppKit

let canvas: CGFloat = 1024
let tile: CGFloat = 824
// Corner radius of Apple's macOS icon template for an 824pt tile.
let radius: CGFloat = 185.4
let shadowBlur: CGFloat = 20
let shadowOffset: CGFloat = -10
let shadowAlpha: CGFloat = 0.3

// The dark palette from ui/src/theme.rs.
func hex(_ v: UInt32, _ a: CGFloat = 1) -> CGColor {
    CGColor(srgbRed: CGFloat(v >> 16 & 0xFF) / 255, green: CGFloat(v >> 8 & 0xFF) / 255,
            blue: CGFloat(v & 0xFF) / 255, alpha: a)
}
let tileTop = hex(0x1C222B)
let tileBottom = hex(0x0A0C0F)
let track = hex(0x222832)
let alive = hex(0x45D483)
let accent = hex(0x72B4F6)
let muted = hex(0xA6AEBB, 0.35)

// The gauge: a ring open at the bottom, filled clockwise from the lower left.
let center = CGPoint(x: canvas / 2, y: 476)
let ring: CGFloat = 245
let stroke: CGFloat = 92
let start = CGFloat.pi * 1.25
let sweep = CGFloat.pi * 1.5
// Shares of the sweep: free space, then what a clean would add.
let free: (CGFloat, CGFloat) = (0, 0.60)
let reclaim: (CGFloat, CGFloat) = (0.72, 0.84)

let args = CommandLine.arguments
guard args.count >= 2,
      let ctx = CGContext(data: nil, width: Int(canvas), height: Int(canvas), bitsPerComponent: 8,
                          bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!,
                          bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue) else {
    FileHandle.standardError.write("usage: make_icon.swift <out.png>\n".data(using: .utf8)!)
    exit(1)
}

func angle(_ share: CGFloat) -> CGFloat { start - sweep * share }

func arc(_ from: CGFloat, _ to: CGFloat, _ color: CGColor) {
    ctx.addArc(center: center, radius: ring, startAngle: angle(from), endAngle: angle(to), clockwise: true)
    ctx.setStrokeColor(color)
    ctx.strokePath()
}

func pill(_ width: CGFloat, _ y: CGFloat, _ color: CGColor) {
    let r = CGRect(x: center.x - width / 2, y: y, width: width, height: 34)
    ctx.addPath(CGPath(roundedRect: r, cornerWidth: 17, cornerHeight: 17, transform: nil))
    ctx.setFillColor(color)
    ctx.fillPath()
}

func sparkle(_ at: CGPoint, _ r: CGFloat) {
    let p = CGMutablePath()
    p.move(to: CGPoint(x: at.x, y: at.y + r))
    p.addQuadCurve(to: CGPoint(x: at.x + r, y: at.y), control: at)
    p.addQuadCurve(to: CGPoint(x: at.x, y: at.y - r), control: at)
    p.addQuadCurve(to: CGPoint(x: at.x - r, y: at.y), control: at)
    p.addQuadCurve(to: CGPoint(x: at.x, y: at.y + r), control: at)
    ctx.addPath(p)
    ctx.setFillColor(CGColor(gray: 1, alpha: 1))
    ctx.fillPath()
}

let frame = CGRect(x: (canvas - tile) / 2, y: (canvas - tile) / 2, width: tile, height: tile)
let shape = CGPath(roundedRect: frame, cornerWidth: radius, cornerHeight: radius, transform: nil)

ctx.saveGState()
ctx.setShadow(offset: CGSize(width: 0, height: shadowOffset), blur: shadowBlur,
              color: CGColor(gray: 0, alpha: shadowAlpha))
ctx.addPath(shape)
ctx.setFillColor(tileBottom)
ctx.fillPath()
ctx.restoreGState()

ctx.saveGState()
ctx.addPath(shape)
ctx.clip()
let gradient = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB)!,
                          colors: [tileTop, tileBottom] as CFArray, locations: [0, 1])!
ctx.drawLinearGradient(gradient, start: CGPoint(x: 0, y: frame.maxY), end: CGPoint(x: 0, y: frame.minY),
                       options: [])
ctx.restoreGState()
ctx.addPath(CGPath(roundedRect: frame.insetBy(dx: 1.5, dy: 1.5), cornerWidth: radius - 1.5,
                   cornerHeight: radius - 1.5, transform: nil))
ctx.setStrokeColor(CGColor(gray: 1, alpha: 0.08))
ctx.setLineWidth(3)
ctx.strokePath()

ctx.setLineCap(.round)
ctx.setLineWidth(stroke)
arc(0, 1, track)
arc(reclaim.0, reclaim.1, accent)
arc(free.0, free.1, alive)

pill(190, center.y + 52, alive)
pill(150, center.y - 9, muted)
pill(110, center.y - 70, muted)

// Just outside the ring where the free space ends.
let tip = angle(free.1)
let out = ring + stroke / 2 + 62
sparkle(CGPoint(x: center.x + out * cos(tip), y: center.y + out * sin(tip)), 50)

guard let image = ctx.makeImage(),
      let png = NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:]) else {
    exit(1)
}
try png.write(to: URL(fileURLWithPath: args[1]))
