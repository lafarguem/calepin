import AppKit
import CalepinCore

final class BoardView: NSView {
  var tool = Tool.pen {
    didSet {
      if tool != oldValue {
        clearSelection()
      }
    }
  }
  var onChange: () -> Void = {}
  var isDrawable = true {
    didSet {
      clearSelection()
    }
  }
  var topLeft = CGPoint.zero {
    didSet {
      show(Viewport(scale: 1, offset: Position(x: Float(topLeft.x), y: Float(topLeft.y))))
    }
  }

  private let board: Board
  private let isOverText: Bool
  private let paper = CALayer()
  private let content = CALayer()
  private let liveStroke = CAShapeLayer()
  private let selection = CAShapeLayer()
  private var livePath = CGMutablePath()
  private var savedStrokes: [String: CAShapeLayer] = [:]
  private var viewport = viewportIdentity()
  private var widthForInk: Float = 0

  override var isFlipped: Bool { true }

  init(board: Board, isOverText: Bool = false) {
    self.board = board
    self.isOverText = isOverText
    super.init(frame: .zero)
    paper.isGeometryFlipped = true
    content.anchorPoint = .zero
    content.addSublayer(liveStroke)
    selection.fillColor = nil
    content.addSublayer(selection)
    paper.addSublayer(content)
    layer = paper
    wantsLayer = true
    show(viewport)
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
    isDrawable || !isOverText ? super.hitTest(point) : nil
  }

  override func updateTrackingAreas() {
    super.updateTrackingAreas()
    trackingAreas.forEach(removeTrackingArea)
    addTrackingArea(
      NSTrackingArea(
        rect: .zero, options: [.mouseMoved, .cursorUpdate, .activeInKeyWindow, .inVisibleRect],
        owner: self))
  }

  override func cursorUpdate(with event: NSEvent) {
    showPointer(event)
  }

  override func mouseMoved(with event: NSEvent) {
    showPointer(event)
  }

  private func showPointer(_ event: NSEvent) {
    guard isDrawable else { return }
    if tool == .select && board.canGrabSelection(position: sample(event).position) {
      NSCursor.openHand.set()
    } else {
      let zoom = CGFloat(viewport.scale)
      NSCursor.pointer(for: tool, zoom: zoom, appearance: effectiveAppearance).set()
    }
  }

  var bottom: CGFloat { CGFloat(board.bottom()) }

  func adopt(_ sketch: FormerSketch, from note: Note, top: CGFloat) {
    change { try note.adoptSketch(ink: board, sketchId: sketch.id, top: Float(top)) }
  }

  func layOut(_ text: TextLayout) {
    if text.widthForInk != widthForInk {
      widthForInk = text.widthForInk
      for stroke in savedStrokes.values {
        stroke.removeFromSuperlayer()
      }
      savedStrokes.removeAll()
    }
    change { try board.layOutText(layout: text) }
  }

  func showReceivedChanges() {
    change(board.refresh)
  }

  private func clearSelection() {
    board.clearSelection()
    showSavedStrokes()
  }

  func undo() {
    change(board.undo)
  }

  func redo() {
    change(board.redo)
  }

  private func change(_ change: () throws -> Void) {
    alertOnFailure(change)
    showSavedStrokes()
    onChange()
  }

  func picture(size: CGSize) -> [Polyline] {
    board.picture(width: Float(size.width), height: Float(size.height))
  }

  override func mouseDown(with event: NSEvent) {
    guard isDrawable else { return }
    if tool == .select && board.canGrabSelection(position: sample(event).position) {
      NSCursor.closedHand.set()
    }
    show(board.touchDown(tool: tool, sample: sample(event)))
  }

  override func mouseDragged(with event: NSEvent) {
    guard isDrawable else { return }
    show(board.touchMove(sample: sample(event)))
  }

  override func mouseUp(with event: NSEvent) {
    guard isDrawable else { return }
    alertOnFailure(board.touchUp)
    livePath = CGMutablePath()
    show([])
    showPointer(event)
    onChange()
  }

  override func scrollWheel(with event: NSEvent) {
    guard !isOverText else { return super.scrollWheel(with: event) }
    let focus = screenPosition(event)
    let moved = Position(
      x: focus.x + Float(event.scrollingDeltaX),
      y: focus.y + Float(event.scrollingDeltaY)
    )
    moveViewport(from: focus, to: moved, zoom: 1)
  }

  override func magnify(with event: NSEvent) {
    guard !isOverText else { return super.magnify(with: event) }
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
      selection.lineWidth = 1.5 / CGFloat(viewport.scale)
      selection.lineDashPattern = [5, 4].map { NSNumber(value: $0 / viewport.scale) }
    }
  }

  private func show(_ outlines: [Outline]) {
    livePath.add(outlines)
    withoutAnimation { liveStroke.path = livePath.copy() }
    showSavedStrokes()
  }

  private func showSavedStrokes() {
    let placements = board.strokePlacements()
    let ids = Set(placements.map(\.id))
    withoutAnimation {
      for (id, stroke) in savedStrokes where !ids.contains(id) {
        stroke.removeFromSuperlayer()
        savedStrokes[id] = nil
      }
      for placement in placements {
        let stroke = savedStrokes[placement.id] ?? addStroke(placement.id)
        stroke.position = CGPoint(placement.position)
      }
      let line = CGMutablePath()
      line.addLines(between: board.selectionLine().map(CGPoint.init))
      selection.path = line
    }
  }

  private func addStroke(_ id: String) -> CAShapeLayer {
    let path = CGMutablePath()
    path.add(board.strokeOutlinesFromItsStart(id: id))
    let stroke = CAShapeLayer()
    stroke.path = path
    stroke.fillColor = liveStroke.fillColor
    content.insertSublayer(stroke, below: liveStroke)
    savedStrokes[id] = stroke
    return stroke
  }

  private func applyColors() {
    effectiveAppearance.performAsCurrentDrawingAppearance {
      withoutAnimation {
        paper.backgroundColor = isOverText ? nil : NSColor.page.cgColor
        selection.strokeColor = NSColor.faint.cgColor
        for stroke in [liveStroke] + savedStrokes.values {
          stroke.fillColor = NSColor.ink.cgColor
        }
      }
    }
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
      addLines(between: outline.vertices.map(CGPoint.init))
      closeSubpath()
    }
  }
}

extension CGPoint {
  fileprivate init(_ position: Position) {
    self.init(x: CGFloat(position.x), y: CGFloat(position.y))
  }
}

private func withoutAnimation(_ change: () -> Void) {
  CATransaction.begin()
  CATransaction.setDisableActions(true)
  change()
  CATransaction.commit()
}
