import AppKit
import CalepinCore
import SwiftUI

struct NotePage: View {
  let state: NotebookState
  let name: String
  let note: Note
  @State private var panels = NotePanels()

  var body: some View {
    NoteEditor(state: state, name: name, note: note, panels: panels)
      .overlay {
        if let search = panels.linkSearch, !search.found.isEmpty {
          LinkSuggestionsPanel(
            search: search, draftFrame: panels.draftFrame, choose: panels.chooseLink)
        }
      }
  }
}

private struct NoteEditor: NSViewRepresentable {
  let state: NotebookState
  let name: String
  let note: Note
  let panels: NotePanels

  func makeCoordinator() -> NoteController {
    NoteController(state: state, note: note, panels: panels)
  }

  func makeNSView(context: Context) -> NSScrollView {
    let scrollView = NSScrollView()
    scrollView.documentView = context.coordinator.makeTextView()
    scrollView.hasVerticalScroller = true
    scrollView.automaticallyAdjustsContentInsets = false
    scrollView.backgroundColor = .page
    return scrollView
  }

  func updateNSView(_ view: NSScrollView, context: Context) {
    (view.documentView as? NoteTextView)?.name = name
  }
}

final class NoteTextView: NSTextView {
  var name: String {
    get { nameLabel.stringValue }
    set {
      nameLabel.stringValue = newValue
      needsLayout = true
    }
  }

  var openSketch: (String) -> BoardView? = { _ in nil }
  var isPenOn = false {
    didSet {
      for sketch in sketches.values {
        sketch.isDrawable = isPenOn
      }
      if !isPenOn {
        removeBlankSketches(except: nil)
      } else {
        window?.makeFirstResponder(nil)
        if sketches.isEmpty {
          addSketch(at: NSMaxRange(selectedRange()))
        }
      }
    }
  }
  private var isDragging = false
  private var sketches: [String: BoardView] = [:]
  private var sketchStarts: [String: Int] = [:]
  private let nameLabel = NSTextField(wrappingLabelWithString: "")

  convenience init(text: String) {
    self.init(usingTextLayoutManager: false)
    textContainer?.replaceLayoutManager(RoundedBackgroundLayoutManager())
    autoresizingMask = .width
    isVerticallyResizable = true
    maxSize = NSSize(width: CGFloat.infinity, height: .infinity)
    allowsUndo = true
    isRichText = false
    isAutomaticQuoteSubstitutionEnabled = false
    isAutomaticDashSubstitutionEnabled = false
    backgroundColor = .page
    insertionPointColor = .ink
    typingAttributes = plainAttributes
    string = text
    linkTextAttributes = [.cursor: NSCursor.pointingHand]
    selectedTextAttributes = [
      .backgroundColor: NSColor.selectedTextBackgroundColor, .foregroundColor: NSColor.ink,
    ]
    nameLabel.font = .instrumentSans(size: 28, weight: .semibold)
    nameLabel.textColor = .ink
    nameLabel.isSelectable = false
    textContainer?.lineFragmentPadding = 2
    addSubview(nameLabel)
  }

  var linkDraft: LinkDraft? {
    let selection = selectedRange()
    guard selection.length == 0 else { return nil }
    return CalepinCore.linkDraft(text: string, cursorUtf16: UInt32(selection.location))
  }

  func insertLink(to page: Item) {
    guard let linkDraft else { return }
    let draft = NSRange(Int(linkDraft.startUtf16)..<selectedRange().location)
    insertText(linkToPageNamed(name: page.name), replacementRange: draft)
  }

  func frameInEditor(of draft: LinkDraft) -> CGRect {
    let start = NSRange(location: Int(draft.startUtf16), length: 1)
    let onScreen = firstRect(forCharacterRange: start, actualRange: nil)
    guard let window, let enclosingScrollView else { return .zero }
    return enclosingScrollView.convert(window.convertFromScreen(onScreen), from: nil)
  }

  func apply(_ spans: [MarkdownSpan]) {
    textStorage?.apply(spans)
    sketchStarts = [:]
    for span in spans {
      if case .sketch(let sketch) = span.style {
        sketchStarts[sketch] = Int(span.startUtf16)
      }
    }
    for (sketch, view) in sketches where sketchStarts[sketch] == nil {
      view.removeFromSuperview()
      sketches[sketch] = nil
    }
    for sketch in sketchStarts.keys where sketches[sketch] == nil {
      if let view = openSketch(sketch) {
        view.isDrawable = isPenOn
        sketches[sketch] = view
        addSubview(view)
      }
    }
    fitSketches()
  }

  func fitSketches() {
    guard let textStorage, let textContainer, !sketchStarts.isEmpty else { return }
    let width = textContainer.size.width - 2 * textContainer.lineFragmentPadding
    guard width > 0 else { return }
    textStorage.beginEditing()
    for (sketch, start) in sketchStarts where start < textStorage.length {
      guard let height = sketches[sketch]?.fitSketch(width: width) else { continue }
      let style = NSMutableParagraphStyle()
      style.minimumLineHeight = height
      style.maximumLineHeight = height
      let line = (string as NSString).paragraphRange(for: NSRange(location: start, length: 0))
      textStorage.addAttribute(.paragraphStyle, value: style, range: line)
    }
    textStorage.endEditing()
    needsLayout = true
    needsDisplay = true
  }

  private func addSketch(at cursor: Int) {
    let insertion = newSketchInsertion(text: string, cursorUtf16: UInt32(cursor))
    insertText(
      insertion.text, replacementRange: NSRange(location: Int(insertion.startUtf16), length: 0))
    removeBlankSketches(except: insertion.sketch)
    layoutSubtreeIfNeeded()
    if let view = sketches[insertion.sketch] {
      view.scrollToVisible(view.bounds)
    }
  }

  private func removeBlankSketches(except kept: String?) {
    for (sketch, view) in sketches where sketch != kept && view.isEmpty {
      if let line = sketchLine(text: string, sketch: sketch) {
        insertText("", replacementRange: NSRange(Int(line.startUtf16)..<Int(line.endUtf16)))
      }
    }
  }

  override func mouseDown(with event: NSEvent) {
    if !isPenOn {
      super.mouseDown(with: event)
    }
  }

  override func mouseDragged(with event: NSEvent) {
    if isPenOn {
      isDragging = true
    } else {
      super.mouseDragged(with: event)
    }
  }

  override func mouseUp(with event: NSEvent) {
    if !isPenOn {
      super.mouseUp(with: event)
    } else if !isDragging {
      addSketch(at: characterIndexForInsertion(at: convert(event.locationInWindow, from: nil)))
    }
    isDragging = false
  }

  override func mouseMoved(with event: NSEvent) {
    if isPenOn {
      NSCursor.arrow.set()
    } else {
      super.mouseMoved(with: event)
    }
  }

  override func setFrameSize(_ newSize: NSSize) {
    let isNewWidth = newSize.width != frame.width
    super.setFrameSize(newSize)
    if isNewWidth {
      fitSketches()
    }
  }

  override func layout() {
    let margin = NSPoint(x: 70, y: 44)
    let width = max(bounds.width - 2 * margin.x, 0)
    let available = NSSize(width: width, height: .infinity)
    let height = nameLabel.sizeThatFits(available).height
    nameLabel.frame = NSRect(origin: margin, size: NSSize(width: width, height: height))
    let inset = NSSize(width: margin.x, height: margin.y + height + 14)
    if textContainerInset != inset {
      textContainerInset = inset
    }
    super.layout()
    placeSketches()
  }

  private func placeSketches() {
    guard let layoutManager, let textContainer else { return }
    for (sketch, start) in sketchStarts where start < (string as NSString).length {
      let glyph = layoutManager.glyphIndexForCharacter(at: start)
      let line = layoutManager.lineFragmentRect(forGlyphAt: glyph, effectiveRange: nil)
      let padding = textContainer.lineFragmentPadding
      sketches[sketch]?.frame = NSRect(
        x: textContainerOrigin.x + padding, y: textContainerOrigin.y + line.minY,
        width: line.width - 2 * padding, height: line.height)
    }
  }
}

private final class RoundedBackgroundLayoutManager: NSLayoutManager {
  override func fillBackgroundRectArray(
    _ rects: UnsafePointer<NSRect>, count: Int, forCharacterRange range: NSRange, color: NSColor
  ) {
    for rect in UnsafeBufferPointer(start: rects, count: count) {
      NSBezierPath(roundedRect: rect, xRadius: 5, yRadius: 5).fill()
    }
  }
}

@MainActor
final class NoteController: NSObject, NSTextViewDelegate {
  private let state: NotebookState
  private let note: Note
  private let panels: NotePanels

  init(state: NotebookState, note: Note, panels: NotePanels) {
    self.state = state
    self.note = note
    self.panels = panels
  }

  func makeTextView() -> NoteTextView {
    let textView = NoteTextView(text: note.text())
    textView.openSketch = { [weak self, weak textView] sketch in
      guard let self, let textView else { return nil }
      return openSketch(sketch, in: textView)
    }
    applyStyles(to: textView)
    textView.delegate = self
    panels.chooseLink = { [weak textView] page in textView?.insertLink(to: page) }
    state.onPenChange = { [weak self, weak textView] in
      if let self {
        textView?.isPenOn = state.isPenOn
      }
    }
    return textView
  }

  func textDidChange(_ notification: Notification) {
    guard let textView = notification.object as? NoteTextView else { return }
    if !textView.hasMarkedText() {
      applyStyles(to: textView)
      textView.typingAttributes = plainAttributes
    }
    alertOnFailure { try note.setText(newText: textView.string) }
    state.refreshOpenedPreview()
    refreshSuggestions(for: textView)
  }

  func textViewDidChangeSelection(_ notification: Notification) {
    guard let textView = notification.object as? NoteTextView else { return }
    refreshSuggestions(for: textView)
  }

  func textView(_ textView: NSTextView, clickedOnLink link: Any, at index: Int) -> Bool {
    guard let pageId = link as? String else { return false }
    state.openLinkedPage(id: pageId)
    return true
  }

  func textView(_ textView: NSTextView, doCommandBy command: Selector) -> Bool {
    guard let search = panels.linkSearch, let page = search.selectedPage else { return false }
    switch command {
    case #selector(NSResponder.moveUp): search.moveSelection(by: -1)
    case #selector(NSResponder.moveDown): search.moveSelection(by: 1)
    case #selector(NSResponder.insertNewline), #selector(NSResponder.insertTab):
      (textView as? NoteTextView)?.insertLink(to: page)
    case #selector(NSResponder.cancelOperation): panels.linkSearch = nil
    default: return false
    }
    return true
  }

  private func openSketch(_ sketch: String, in textView: NoteTextView) -> BoardView? {
    guard let board = try? note.openSketch(sketch: sketch) else { return nil }
    let view = BoardView(board: board, isSketch: true)
    view.onPress = { [weak self, weak view] in
      guard let self, let view else { return }
      view.tool = state.tool
      state.activeSketch = view
    }
    view.onChange = { [weak textView] in textView?.fitSketches() }
    return view
  }

  private func applyStyles(to textView: NoteTextView) {
    textView.apply(state.notebook.markdownSpans(text: textView.string))
  }

  private func refreshSuggestions(for textView: NoteTextView) {
    guard let draft = textView.linkDraft else {
      panels.linkSearch = nil
      return
    }
    alertOnFailure {
      let search = try panels.linkSearch ?? state.newSearch()
      if search.query != draft.query {
        search.query = draft.query
      }
      panels.linkSearch = search
      panels.draftFrame = textView.frameInEditor(of: draft)
    }
  }
}

private let plainFont = NSFont.instrumentSans(size: 16)
private let paragraphStyle: NSParagraphStyle = {
  let style = NSMutableParagraphStyle()
  style.lineSpacing = 4.5
  return style
}()
private let plainAttributes: [NSAttributedString.Key: Any] = [
  .font: plainFont, .foregroundColor: NSColor.ink, .paragraphStyle: paragraphStyle,
]

extension NSTextStorage {
  fileprivate func apply(_ spans: [MarkdownSpan]) {
    beginEditing()
    setAttributes(plainAttributes, range: NSRange(location: 0, length: length))
    for span in spans {
      apply(span.style, to: NSRange(Int(span.startUtf16)..<Int(span.endUtf16)))
    }
    endEditing()
  }

  private func apply(_ style: MarkdownStyle, to range: NSRange) {
    switch style {
    case .heading(let fontScale):
      let size = plainFont.pointSize * CGFloat(fontScale)
      addAttribute(.font, value: NSFont.instrumentSans(size: size, weight: .semibold), range: range)
    case .bold:
      changeFonts(in: range) { NSFontManager.shared.convert($0, toHaveTrait: .boldFontMask) }
    case .italic:
      changeFonts(in: range) { NSFontManager.shared.convert($0, toHaveTrait: .italicFontMask) }
    case .strikethrough:
      addAttribute(
        .strikethroughStyle, value: NSUnderlineStyle.single.rawValue, range: range)
      addAttribute(.foregroundColor, value: NSColor.faint, range: range)
    case .code:
      changeFonts(in: range) { .monospacedSystemFont(ofSize: $0.pointSize, weight: .regular) }
    case .quote:
      addAttribute(.foregroundColor, value: NSColor.faint, range: range)
    case .webLink(let url):
      addAttribute(.foregroundColor, value: NSColor.webLink, range: range)
      if let url = URL(string: url) {
        addAttribute(.link, value: url, range: range)
      }
    case .pageLink(let page):
      let background: NSColor = page.kind == .whiteboard ? .ink : .noteLink
      addAttributes(
        [.link: page.id, .foregroundColor: page.linkColor, .backgroundColor: background],
        range: range)
    case .pageLinkSymbol(let page):
      changeFonts(in: range) { .instrumentSans(size: $0.pointSize) }
      addAttribute(
        .foregroundColor, value: page.linkColor.withAlphaComponent(0.5), range: range)
    case .sketch:
      addAttribute(.foregroundColor, value: NSColor.clear, range: range)
    case .symbol:
      changeFonts(in: range) { .instrumentSans(size: $0.pointSize) }
      addAttribute(.foregroundColor, value: NSColor.symbol, range: range)
    }
  }

  private func changeFonts(in range: NSRange, _ change: (NSFont) -> NSFont) {
    enumerateAttribute(.font, in: range) { font, range, _ in
      addAttribute(.font, value: change(font as? NSFont ?? plainFont), range: range)
    }
  }
}

extension LinkedPage {
  fileprivate var linkColor: NSColor {
    kind == .whiteboard ? .page : .ink
  }
}
