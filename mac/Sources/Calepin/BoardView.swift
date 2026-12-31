import AppKit
import CalepinCore

final class BoardView: NSView {
  var tool = Tool.pen
  var onChange: () -> Void = {}
  var onPress: () -> Void = {}
  var onDraw: () -> Void = {}
  var isDrawable = true {
    didSet {
      fadeBorder()
      window?.invalidateCursorRects(for: self)
    }
  }
  var isChosen = false {
    didSet {
      if isChosen != oldValue {
        fadeBorder()
      }
    }
  }
  private(set) var sketchHeight: CGFloat = 0

  private let board: Board
  private let isSketch: Bool
  private let paper = CALayer()
  private let content = CALayer()
  private let liveStroke = CAShapeLayer()
  private var livePath = CGMutablePath()
  private var savedStrokes: [String: CAShapeLayer] = [:]
  private var viewport = viewportIdentity()

  override var isFlipped: Bool { true }

  init(board: Board, isSketch: Bool = false) {
    self.board = board
    self.isSketch = isSketch
    super.init(frame: .zero)
    paper.isGeometryFlipped = true
    content.anchorPoint = .zero
    content.addSublayer(liveStroke)
    paper.addSublayer(content)
    layer = paper
    wantsLayer = true
    showSavedStrokes()
    applyColors()
  }

  @available(*, unavailable)
  required init?(coder: NSCoder) {
    nil
  }

  override func viewDidChangeEffectiveAppearance() {
    super.viewDidChangeEffectiveAppearance()
    applyColors()
  }

  override func hitTest(_ point: NSPoint) -> NSView? {
    isDrawable ? super.hitTest(point) : nil
  }

  override func resetCursorRects() {
    if isDrawable {
      addCursorRect(bounds, cursor: isSketch ? .crosshair : .arrow)
    }
  }

  var isEmpty: Bool { board.isEmpty() }

  func settleSketch(width: CGFloat) {
    show(board.sketchViewport(width: Float(width)))
    sketchHeight = CGFloat(board.sketchHeight(viewport: viewport, minHeight: 0))
  }

  private func growSketch() {
    if isSketch {
      sketchHeight = CGFloat(
        board.sketchHeight(viewport: viewport, minHeight: Float(sketchHeight)))
    }
  }

  private func fadeBorder() {
    let fade = CABasicAnimation(keyPath: "borderColor")
    fade.fromValue = paper.presentation()?.borderColor ?? paper.borderColor
    fade.duration = 0.25
    applyColors()
    paper.add(fade, forKey: "border")
  }

  func undo() {
    alertOnFailure(board.undo)
    showSavedStrokes()
    growSketch()
    onChange()
  }

  func redo() {
    alertOnFailure(board.redo)
    showSavedStrokes()
    growSketch()
    onChange()
  }

  func picture(size: CGSize) -> [Polyline] {
    board.picture(width: Float(size.width), height: Float(size.height))
  }

  override func mouseDown(with event: NSEvent) {
    onPress()
    show(board.touchDown(tool: tool, sample: sample(event)))
  }

  override func mouseDragged(with event: NSEvent) {
    show(board.touchMove(sample: sample(event)))
    growSketch()
    onDraw()
  }

  override func mouseUp(with event: NSEvent) {
    alertOnFailure(board.touchUp)
    livePath = CGMutablePath()
    show([])
    onChange()
  }

  override func scrollWheel(with event: NSEvent) {
    guard !isSketch else { return super.scrollWheel(with: event) }
    let focus = screenPosition(event)
    let moved = Position(
      x: focus.x + Float(event.scrollingDeltaX),
      y: focus.y + Float(event.scrollingDeltaY)
    )
    moveViewport(from: focus, to: moved, zoom: 1)
  }

  override func magnify(with event: NSEvent) {
    guard !isSketch else { return super.magnify(with: event) }
    let focus = screenPosition(event)
    moveViewport(from: focus, to: focus, zoom: Float(1 + event.magnification))
  }

  private func moveViewport(from before: Position, to after: Position, zoom: Float) {
    show(
      viewportTransformed(viewport: viewport, focusBefore: before, focusAfter: after, zoom: zoom))
  }

  private func show(_ viewport: Viewport) {
    self.viewport = viewport
    withoutAnimation {
      content.setAffineTransform(
        CGAffineTransform(
          a: CGFloat(viewport.scale), b: 0, c: 0, d: CGFloat(viewport.scale),
          tx: CGFloat(viewport.offset.x), ty: CGFloat(viewport.offset.y)))
    }
  }

  private func show(_ outlines: [Outline]) {
    livePath.add(outlines)
    withoutAnimation { liveStroke.path = livePath.copy() }
    showSavedStrokes()
  }

  private func showSavedStrokes() {
    let ids = Set(board.strokeIds())
    withoutAnimation {
      for (id, stroke) in savedStrokes where !ids.contains(id) {
        stroke.removeFromSuperlayer()
        savedStrokes[id] = nil
      }
      for id in ids where savedStrokes[id] == nil {
        let path = CGMutablePath()
        path.add(board.strokeOutlines(id: id))
        let stroke = CAShapeLayer()
        stroke.path = path
        stroke.fillColor = liveStroke.fillColor
        content.addSublayer(stroke)
        savedStrokes[id] = stroke
      }
    }
  }

  private func applyColors() {
    effectiveAppearance.performAsCurrentDrawingAppearance {
      withoutAnimation {
        paper.backgroundColor = NSColor.page.cgColor
        paper.borderColor = borderColor.cgColor
        paper.borderWidth = isSketch ? 1 : 0
        paper.cornerRadius = isSketch ? 7 : 0
        for stroke in [liveStroke] + savedStrokes.values {
          stroke.fillColor = NSColor.ink.cgColor
        }
      }
    }
  }

  private var borderColor: NSColor {
    if isChosen { .ink } else if isDrawable { .symbol } else { .clear }
  }

  private func sample(_ event: NSEvent) -> Sample {
    Sample(
      position: viewportToBoard(viewport: viewport, screen: screenPosition(event)),
      time: event.timestamp
    )
  }

  private func screenPosition(_ event: NSEvent) -> Position {
    let point = convert(event.locationInWindow, from: nil)
    return Position(x: Float(point.x), y: Float(point.y))
  }
}

extension CGMutablePath {
  fileprivate func add(_ outlines: [Outline]) {
    for outline in outlines {
      addLines(between: outline.vertices.map { CGPoint(x: CGFloat($0.x), y: CGFloat($0.y)) })
      closeSubpath()
    }
  }
}

private func withoutAnimation(_ change: () -> Void) {
  CATransaction.begin()
  CATransaction.setDisableActions(true)
  change()
  CATransaction.commit()
}
