import AppKit
import CalepinCore
import SwiftUI

struct NoteEditor: NSViewRepresentable {
  let note: Note

  func makeCoordinator() -> NoteSaver {
    NoteSaver(note: note)
  }

  func makeNSView(context: Context) -> NSScrollView {
    let scrollView = NSTextView.scrollableTextView()
    if let textView = scrollView.documentView as? NSTextView {
      textView.allowsUndo = true
      textView.isRichText = false
      textView.isAutomaticQuoteSubstitutionEnabled = false
      textView.isAutomaticDashSubstitutionEnabled = false
      textView.textContainerInset = NSSize(width: 12, height: 16)
      textView.typingAttributes = plainAttributes
      textView.string = note.text()
      textView.textStorage?.applyMarkdownStyles()
      textView.delegate = context.coordinator
    }
    return scrollView
  }

  func updateNSView(_ view: NSScrollView, context: Context) {}
}

@MainActor
final class NoteSaver: NSObject, NSTextViewDelegate {
  private let note: Note

  init(note: Note) {
    self.note = note
  }

  func textDidChange(_ notification: Notification) {
    guard let textView = notification.object as? NSTextView else { return }
    if !textView.hasMarkedText() {
      textView.textStorage?.applyMarkdownStyles()
      textView.typingAttributes = plainAttributes
    }
    alertOnFailure { try note.setText(newText: textView.string) }
  }
}

private let plainFont = NSFont.systemFont(ofSize: 15)
private let plainAttributes: [NSAttributedString.Key: Any] = [
  .font: plainFont, .foregroundColor: NSColor.textColor,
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
      addAttribute(.font, value: NSFont.boldSystemFont(ofSize: size), range: range)
    case .bold:
      changeFonts(in: range) { NSFontManager.shared.convert($0, toHaveTrait: .boldFontMask) }
    case .italic:
      changeFonts(in: range) { NSFontManager.shared.convert($0, toHaveTrait: .italicFontMask) }
    case .strikethrough:
      addAttribute(
        .strikethroughStyle, value: NSUnderlineStyle.single.rawValue, range: range)
    case .code:
      changeFonts(in: range) { .monospacedSystemFont(ofSize: $0.pointSize, weight: .regular) }
    case .quote:
      addAttribute(.foregroundColor, value: NSColor.secondaryLabelColor, range: range)
    case .link:
      addAttribute(.foregroundColor, value: NSColor.linkColor, range: range)
    case .symbol:
      addAttribute(.foregroundColor, value: NSColor.tertiaryLabelColor, range: range)
    }
  }

  private func changeFonts(in range: NSRange, _ change: (NSFont) -> NSFont) {
    enumerateAttribute(.font, in: range) { font, range, _ in
      addAttribute(.font, value: change(font as? NSFont ?? plainFont), range: range)
    }
  }
}
