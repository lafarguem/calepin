import AppKit
import CalepinCore
import SwiftUI

struct NotePage: View {
  let state: NotebookState
  let name: String
  let note: Note
  @State private var suggestions = LinkSuggestions()

  var body: some View {
    NoteEditor(state: state, name: name, note: note, suggestions: suggestions)
      .overlay {
        if let search = suggestions.search, !search.found.isEmpty {
          LinkSuggestionsPanel(
            search: search, draftFrame: suggestions.draftFrame, choose: suggestions.choose)
        }
      }
  }
}

private struct NoteEditor: NSViewRepresentable {
  let state: NotebookState
  let name: String
  let note: Note
  let suggestions: LinkSuggestions

  func makeCoordinator() -> NoteController {
    NoteController(state: state, note: note, suggestions: suggestions)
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
  private let suggestions: LinkSuggestions

  init(state: NotebookState, note: Note, suggestions: LinkSuggestions) {
    self.state = state
    self.note = note
    self.suggestions = suggestions
  }

  func makeTextView() -> NoteTextView {
    let textView = NoteTextView(text: note.text())
    applyStyles(to: textView)
    textView.delegate = self
    suggestions.choose = { [weak textView] page in textView?.insertLink(to: page) }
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
    guard let search = suggestions.search, let page = search.selectedPage else { return false }
    switch command {
    case #selector(NSResponder.moveUp): search.moveSelection(by: -1)
    case #selector(NSResponder.moveDown): search.moveSelection(by: 1)
    case #selector(NSResponder.insertNewline), #selector(NSResponder.insertTab):
      (textView as? NoteTextView)?.insertLink(to: page)
    case #selector(NSResponder.cancelOperation): suggestions.search = nil
    default: return false
    }
    return true
  }

  private func applyStyles(to textView: NSTextView) {
    textView.textStorage?.apply(state.notebook.markdownSpans(text: textView.string))
  }

  private func refreshSuggestions(for textView: NoteTextView) {
    guard let draft = textView.linkDraft else {
      suggestions.search = nil
      return
    }
    alertOnFailure {
      let search = try suggestions.search ?? state.newSearch()
      if search.query != draft.query {
        search.query = draft.query
      }
      suggestions.search = search
      suggestions.draftFrame = textView.frameInEditor(of: draft)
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
