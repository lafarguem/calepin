package calepin.app

import androidx.compose.foundation.text.input.OutputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.material3.ColorScheme
import androidx.compose.ui.text.SpanStyle
import androidx.compose.ui.text.font.FontFamily
import androidx.compose.ui.text.font.FontStyle
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextDecoration
import androidx.compose.ui.unit.em
import calepin.core.MarkdownStyle
import calepin.core.markdownSpans

class MarkdownStyling(private val colors: ColorScheme) : OutputTransformation {
    override fun TextFieldBuffer.transformOutput() {
        for (span in markdownSpans(asCharSequence().toString())) {
            addStyle(spanStyle(span.style), span.startUtf16.toInt(), span.endUtf16.toInt())
        }
    }

    private fun spanStyle(style: MarkdownStyle): SpanStyle = when (style) {
        is MarkdownStyle.Heading ->
            SpanStyle(fontSize = style.fontScale.em, fontWeight = FontWeight.Bold)
        MarkdownStyle.Bold -> SpanStyle(fontWeight = FontWeight.Bold)
        MarkdownStyle.Italic -> SpanStyle(fontStyle = FontStyle.Italic)
        MarkdownStyle.Strikethrough -> SpanStyle(textDecoration = TextDecoration.LineThrough)
        MarkdownStyle.Code -> SpanStyle(fontFamily = FontFamily.Monospace)
        MarkdownStyle.Quote -> SpanStyle(color = colors.onSurfaceVariant)
        MarkdownStyle.Link -> SpanStyle(color = colors.primary)
        MarkdownStyle.Symbol -> SpanStyle(color = colors.outline)
    }
}
