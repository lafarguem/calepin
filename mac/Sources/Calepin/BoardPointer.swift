import AppKit
import CalepinCore

extension NSCursor {
  static func pointer(for tool: Tool, zoom: CGFloat, appearance: NSAppearance) -> NSCursor {
    switch tool {
    case .pen: pointer(.pen, tip: CGPoint(x: 4, y: 20), appearance: appearance)
    case .select: pointer(.select, tip: CGPoint(x: 7, y: 20.5), appearance: appearance)
    case .eraser: eraserPointer(radius: CGFloat(eraserRadius()) * zoom, appearance: appearance)
    }
  }

  private static func pointer(
    _ icon: ControlIcon, tip: CGPoint, appearance: NSAppearance
  ) -> NSCursor {
    let path = NSBezierPath()
    for line in iconLinesOn24UnitGrid(icon: icon) {
      let points = line.positions.map { CGPoint(x: CGFloat($0.x), y: CGFloat($0.y)) }
      path.move(to: points[0])
      points.dropFirst().forEach(path.line)
    }
    return pointer(path, side: 24, tip: tip, appearance: appearance)
  }

  private static func eraserPointer(radius: CGFloat, appearance: NSAppearance) -> NSCursor {
    let margin: CGFloat = 2
    let side = 2 * (radius + margin)
    let circle = NSRect(x: margin, y: margin, width: 2 * radius, height: 2 * radius)
    return pointer(
      NSBezierPath(ovalIn: circle), side: side, tip: CGPoint(x: side / 2, y: side / 2),
      appearance: appearance)
  }

  private static func pointer(
    _ path: NSBezierPath, side: CGFloat, tip: CGPoint, appearance: NSAppearance
  ) -> NSCursor {
    path.lineCapStyle = .round
    path.lineJoinStyle = .round
    let image = NSImage(size: NSSize(width: side, height: side), flipped: true) { _ in
      appearance.performAsCurrentDrawingAppearance {
        for (color, width) in [(NSColor.page, 4.0), (NSColor.ink, 1.5)] {
          color.setStroke()
          path.lineWidth = width
          path.stroke()
        }
      }
      return true
    }
    return NSCursor(image: image, hotSpot: tip)
  }
}
