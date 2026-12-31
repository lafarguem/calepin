package calepin.app

import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.em
import calepin.core.ItemKind
import calepin.core.LinkedPage
import calepin.core.MarkdownSpan
import calepin.core.MarkdownStyle

class MarkdownStyling(
    private val spans: (String) -> List<MarkdownSpan>,
    private val rowCount: (String) -> Int,
    private val colours: Colours,
) : OutputTransformation {
    override fun TextFieldBuffer.transformOutput() {
        for (span in spans(asCharSequence().toString()).asReversed()) {
            val sketch = (span.style as? MarkdownStyle.Sketch)?.sketch ?: continue
            val end = span.endUtf16.toInt()
            replace(end, end, "\n".repeat(rowCount(sketch) - 1))
        }
        for (span in spans(asCharSequence().toString())) {
            addStyle(spanStyle(span.style), span.startUtf16.toInt(), span.endUtf16.toInt())
        }
    }

    private fun spanStyle(style: MarkdownStyle): SpanStyle = when (style) {
        is MarkdownStyle.Heading ->
            SpanStyle(fontSize = style.fontScale.em, fontWeight = FontWeight.SemiBold)
        MarkdownStyle.Bold -> SpanStyle(fontWeight = FontWeight.Bold)
        MarkdownStyle.Italic -> SpanStyle(fontStyle = FontStyle.Italic)
        MarkdownStyle.Strikethrough ->
            SpanStyle(colours.faint, textDecoration = TextDecoration.LineThrough)
        MarkdownStyle.Code -> SpanStyle(fontFamily = FontFamily.Monospace)
        MarkdownStyle.Quote -> SpanStyle(color = colours.faint)
        is MarkdownStyle.WebLink -> SpanStyle(color = colours.webLink)
        is MarkdownStyle.PageLink -> SpanStyle(color = colours.linkText(style.page))
        is MarkdownStyle.PageLinkSymbol ->
            SpanStyle(colours.linkText(style.page).copy(alpha = 0.5f), fontWeight = FontWeight.Normal)
        is MarkdownStyle.Sketch -> SpanStyle(color = Color.Transparent)
        MarkdownStyle.Symbol ->
            SpanStyle(colours.symbol, fontWeight = FontWeight.Normal)
    }
}

private fun Colours.linkText(linked: LinkedPage) =
    if (linked.kind == ItemKind.WHITEBOARD) page else ink
