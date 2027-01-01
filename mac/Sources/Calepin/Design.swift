import AppKit
import CalepinCore
import SwiftUI

extension NSColor {
  static let page = named(\.page)
  static let side = named(\.side)
  static let ink = named(\.ink)
  static let faint = named(\.faint)
  static let symbol = named(\.symbol)
  static let line = named(\.line)
  static let selected = named(\.selected)
  static let noteLink = named(\.noteLink)
  static let webLink = named(\.webLink)

  private static func named(_ role: KeyPath<Palette, UInt32>) -> NSColor {
    let light = NSColor(rgb: paletteRgb(dark: false)[keyPath: role])
    let dark = NSColor(rgb: paletteRgb(dark: true)[keyPath: role])
    return NSColor(name: nil) { appearance in
      appearance.bestMatch(from: [.aqua, .darkAqua]) == .darkAqua ? dark : light
    }
  }

  private convenience init(rgb: UInt32) {
    self.init(
      srgbRed: CGFloat(rgb >> 16 & 0xFF) / 255, green: CGFloat(rgb >> 8 & 0xFF) / 255,
      blue: CGFloat(rgb & 0xFF) / 255, alpha: 1)
  }
}

extension NSFont {
  static func instrumentSans(size: CGFloat, weight: NSFont.Weight = .regular) -> NSFont {
    let descriptor = NSFontDescriptor(fontAttributes: [
      .family: "Instrument Sans",
      .traits: [NSFontDescriptor.TraitKey.weight: weight],
    ])
    return NSFont(descriptor: descriptor, size: size) ?? .systemFont(ofSize: size, weight: weight)
  }
}

extension Font {
  static func instrumentSans(size: CGFloat, weight: NSFont.Weight = .regular) -> Font {
    Font(NSFont.instrumentSans(size: size, weight: weight))
  }
}

struct LineDrawing: View {
  let lines: [Polyline]
  var scale: CGFloat = 1
  let lineWidth: CGFloat

  var body: some View {
    Path { path in
      for line in lines {
        path.addLines(
          line.positions.map { CGPoint(x: CGFloat($0.x) * scale, y: CGFloat($0.y) * scale) })
      }
    }
    .stroke(style: StrokeStyle(lineWidth: lineWidth, lineCap: .round, lineJoin: .round))
  }
}

struct IconView: View {
  let icon: ControlIcon
  let size: CGFloat

  var body: some View {
    let scale = size / 24
    LineDrawing(lines: iconLinesOn24UnitGrid(icon: icon), scale: scale, lineWidth: 1.5 * scale)
      .frame(width: size, height: size)
  }
}

extension Animation {
  @MainActor static var gentle: Animation? {
    NSWorkspace.shared.accessibilityDisplayShouldReduceMotion
      ? nil : .timingCurve(0.1, 0.8, 0.2, 1, duration: 0.25)
  }
}

extension AnyTransition {
  static let panel = scale(scale: 0.97).combined(with: .opacity)
}

struct PressButtonStyle: PrimitiveButtonStyle {
  func makeBody(configuration: Configuration) -> some View {
    configuration.label
      .onLongPressGesture(minimumDuration: 0, perform: configuration.trigger)
  }
}

extension View {
  func highlighted(_ isHighlighted: Bool) -> some View {
    background(
      Color(nsColor: isHighlighted ? .selected : .clear), in: RoundedRectangle(cornerRadius: 7)
    )
    .animation(.gentle, value: isHighlighted)
  }

  func floating(in shape: some Shape) -> some View {
    background {
      shape.fill(Color(nsColor: .page))
        .shadow(color: .black.opacity(0.13), radius: 8, y: 4)
    }
    .overlay(shape.stroke(Color(nsColor: .line)))
  }
}
