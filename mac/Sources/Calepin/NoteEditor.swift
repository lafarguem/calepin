import AppKit
import CalepinCore
import SwiftUI

struct NoteEditor: NSViewRepresentable {
  let name: String
  let note: Note
  let onChange: () -> Void

  func makeCoordinator() -> NoteSaver {
    NoteSaver(note: note, onChange: onChange)
  }

  func makeNSView(context: Context) -> NSScrollView {
    let textView = NoteTextView(text: note.text())
    textView.delegate = context.coordinator
    let scrollView = NSScrollView()
    scrollView.documentView = textView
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
    self.init(frame: .zero)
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
    textStorage?.applyMarkdownStyles()
    nameLabel.font = .instrumentSans(size: 28, weight: .semibold)
    nameLabel.textColor = .ink
    nameLabel.isSelectable = false
    textContainer?.lineFragmentPadding = 2
    addSubview(nameLabel)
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

@MainActor
final class NoteSaver: NSObject, NSTextViewDelegate {
  private let note: Note
  private let onChange: () -> Void

  init(note: Note, onChange: @escaping () -> Void) {
    self.note = note
    self.onChange = onChange
  }

  func textDidChange(_ notification: Notification) {
    guard let textView = notification.object as? NSTextView else { return }
    if !textView.hasMarkedText() {
      textView.textStorage?.applyMarkdownStyles()
      textView.typingAttributes = plainAttributes
    }
    alertOnFailure { try note.setText(newText: textView.string) }
    onChange()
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
  fileprivate func applyMarkdownStyles() {
    beginEditing()
    setAttributes(plainAttributes, range: NSRange(location: 0, length: length))
    for span in markdownSpans(text: string) {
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
    case .link:
      addAttribute(.foregroundColor, value: NSColor.webLink, range: range)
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
