import AppKit
import CalepinCore
import SwiftUI

struct NotePage: View {
  let state: NotebookState
  let name: String
  let note: Note
  let ink: BoardView
  var isEditable = true
  @State private var panels = NotePanels()

  var body: some View {
    NoteEditor(
      state: state, name: name, note: note, ink: ink, isEditable: isEditable, panels: panels
    )
    .overlay {
      let search = panels.linkSearch.flatMap { $0.found.isEmpty ? nil : $0 }
      ZStack {
        if let search {
          LinkSuggestionsPanel(
            search: search, draftFrame: panels.draftFrame, choose: panels.chooseLink)
        }
      }
      .animation(.gentle, value: search == nil)
    }
  }
}

private struct NoteEditor: NSViewRepresentable {
  let state: NotebookState
  let name: String
  let note: Note
  let ink: BoardView
  let isEditable: Bool
  let panels: NotePanels

  func makeCoordinator() -> NoteController {
    NoteController(state: state, note: note, panels: panels)
  }

  func makeNSView(context: Context) -> NSScrollView {
    let scrollView = NSScrollView()
    scrollView.documentView = context.coordinator.makeTextView(ink: ink, isEditable: isEditable)
    scrollView.hasVerticalScroller = true
    scrollView.automaticallyAdjustsContentInsets = false
    scrollView.backgroundColor = .page
    return scrollView
  }

  func updateNSView(_ view: NSScrollView, context: Context) {
    (view.documentView as? NoteTextView)?.name = name
    ink.tool = state.tool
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

  private let ink: BoardView
  private let textLeft: CGFloat = 72
  private let layoutStorage = NSTextStorage()
  private let noteLayoutManager = NoteLayoutManager()
  private let nameLabel = NSTextField(wrappingLabelWithString: "")

  init(text: String, ink: BoardView) {
    self.ink = ink
    let textContainer = NSTextContainer(size: NSSize(width: 524, height: CGFloat.infinity))
    textContainer.lineFragmentPadding = 2
    layoutStorage.addLayoutManager(noteLayoutManager)
    noteLayoutManager.delegate = noteLayoutManager
    noteLayoutManager.addTextContainer(textContainer)
    super.init(frame: .zero, textContainer: textContainer)
    autoresizingMask = [.width, .height]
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
    addSubview(nameLabel)
    addSubview(ink)
    ink.onChange = { [weak self] in
      if let self {
        setFrameSize(frame.size)
      }
    }
  }

  @available(*, unavailable)
  required init?(coder: NSCoder) {
    nil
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

  func replaceText(with newText: String) {
    let edit = textEdit(old: string, new: newText)
    let replaced = NSRange(Int(edit.startUtf16)..<Int(edit.endUtf16))
    let added = edit.replacement.utf16.count
    let selection = selectedRange()
    func moved(_ index: Int) -> Int {
      if index <= replaced.location { return index }
      if index >= replaced.upperBound { return index + added - replaced.length }
      return replaced.location + min(index - replaced.location, added)
    }
    textStorage?.replaceCharacters(in: replaced, with: edit.replacement)
    setSelectedRange(NSRange(moved(selection.location)..<moved(selection.upperBound)))
    undoManager?.removeAllActions()
  }

  func apply(_ spans: [MarkdownSpan]) {
    textStorage?.apply(spans)
  }

  func adopt(_ sketches: [FormerSketch], from note: Note) {
    for sketch in sketches {
      ink.adopt(sketch, from: note, top: rectOfRow(at: sketch.startUtf16).minY)
    }
  }

  func layOutInk() {
    guard let textContainer else { return }
    noteLayoutManager.ensureLayout(for: textContainer)
    let lines = lineRangesUtf16(text: string).map { line in
      LineExtent(
        top: Float(rectOfRow(at: line.startUtf16).minY),
        bottom: Float(rectOfRow(at: line.endUtf16).maxY))
    }
    let narrowest = NotebookView.narrowestPageWidth
    ink.layOut(
      TextLayout(
        lines: lines, widthForInk: Float(max(bounds.width, narrowest) - textLeft),
        narrowestWidthForInk: Float(narrowest - textLeft)))
  }

  private func rectOfRow(at index: UInt32) -> NSRect {
    let emptyLastRow = noteLayoutManager.extraLineFragmentRect
    if index == string.utf16.count, emptyLastRow.height > 0 || string.isEmpty {
      return emptyLastRow
    }
    let glyph = min(
      noteLayoutManager.glyphIndexForCharacter(at: Int(index)), noteLayoutManager.numberOfGlyphs - 1
    )
    return noteLayoutManager.lineFragmentUsedRect(forGlyphAt: glyph, effectiveRange: nil)
  }

  override func mouseMoved(with event: NSEvent) {
    if !ink.isDrawable {
      super.mouseMoved(with: event)
    }
  }

  override func cursorUpdate(with event: NSEvent) {
    if !ink.isDrawable {
      super.cursorUpdate(with: event)
    }
  }

  override func setFrameSize(_ newSize: NSSize) {
    let roomBelowInk: CGFloat = 300
    let needed = max(
      newSize.height, enclosingScrollView?.contentSize.height ?? 0,
      ink.bottom > 0 ? ink.topLeft.y + ink.bottom + roomBelowInk : 0)
    super.setFrameSize(NSSize(width: newSize.width, height: needed))
  }

  override func layout() {
    let margin = NSPoint(x: textLeft - 2, y: 44)
    let width = max(bounds.width - 2 * margin.x, 0)
    let available = NSSize(width: width, height: .infinity)
    let height = nameLabel.sizeThatFits(available).height
    nameLabel.frame = NSRect(origin: margin, size: NSSize(width: width, height: height))
    let inset = NSSize(width: margin.x, height: margin.y + height + 14)
    if textContainerInset != inset {
      textContainerInset = inset
    }
    super.layout()
    let isNewWidth = ink.frame.width != bounds.width
    ink.frame = bounds
    ink.topLeft = CGPoint(x: textLeft, y: textContainerOrigin.y)
    if isNewWidth {
      layOutInk()
    }
  }
}

private final class NoteLayoutManager: NSLayoutManager, NSLayoutManagerDelegate {
  func layoutManager(
    _ layoutManager: NSLayoutManager,
    shouldSetLineFragmentRect lineFragmentRect: UnsafeMutablePointer<NSRect>,
    lineFragmentUsedRect: UnsafeMutablePointer<NSRect>,
    baselineOffset: UnsafeMutablePointer<CGFloat>, in textContainer: NSTextContainer,
    forGlyphRange glyphRange: NSRange
  ) -> Bool {
    guard let textStorage else { return false }
    let row = characterRange(forGlyphRange: glyphRange, actualGlyphRange: nil)
    let isLastRow = NSMaxRange(row) == textStorage.length && !textStorage.string.hasSuffix("\n")
    if isLastRow {
      return false
    }
    let style = textStorage.attribute(.paragraphStyle, at: row.location, effectiveRange: nil)
    // WHY: AppKit draws the caret as tall as the used rect, which includes the spacing below a row
    lineFragmentUsedRect.pointee.size.height -= (style as? NSParagraphStyle)?.lineSpacing ?? 0
    return true
  }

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

  func makeTextView(ink: BoardView, isEditable: Bool) -> NoteTextView {
    let lineHeight =
      NSLayoutManager().defaultLineHeight(for: plainFont) + paragraphStyle.lineSpacing
    var saved = TextWithFormerSketches(text: note.text(), sketches: [])
    alertOnFailure { saved = try note.textWithEmptyLinesForSketches(lineHeight: Float(lineHeight)) }
    let textView = NoteTextView(text: saved.text, ink: ink)
    applyStyles(to: textView)
    textView.adopt(saved.sketches, from: note)
    if !saved.sketches.isEmpty {
      alertOnFailure { try note.setText(newText: saved.text) }
    }
    textView.layOutInk()
    textView.delegate = self
    textView.isEditable = isEditable
    guard isEditable else { return textView }
    state.showReceivedNote = { [weak self, weak textView] in
      if let self, let textView {
        showReceivedChanges(in: textView, ink: ink)
      }
    }
    panels.chooseLink = { [weak textView] page in textView?.insertLink(to: page) }
    return textView
  }

  private func showReceivedChanges(in textView: NoteTextView, ink: BoardView) {
    let isComposingLetter = textView.hasMarkedText()
    if isComposingLetter {
      Task {
        try await Task.sleep(for: .seconds(1))
        showReceivedChanges(in: textView, ink: ink)
      }
      return
    }
    alertOnFailure {
      let text = try note.refresh()
      if text != textView.string {
        textView.replaceText(with: text)
      }
      applyStyles(to: textView)
      textView.layOutInk()
      ink.showReceivedChanges()
    }
  }

  func textDidChange(_ notification: Notification) {
    guard let textView = notification.object as? NoteTextView else { return }
    if !textView.hasMarkedText() {
      applyStyles(to: textView)
      textView.typingAttributes = plainAttributes
    }
    alertOnFailure { try note.setText(newText: textView.string) }
    textView.layOutInk()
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
