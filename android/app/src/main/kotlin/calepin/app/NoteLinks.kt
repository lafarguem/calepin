package calepin.app

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.input.pointer.PointerEventPass
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.dp
import calepin.core.ItemKind
import calepin.core.MarkdownSpan
import calepin.core.MarkdownStyle

class NoteLinks(
    private val spans: (String) -> List<MarkdownSpan>,
    private val openPage: (String) -> Unit,
    private val openUrl: (String) -> Unit,
) {
    var textLayout by mutableStateOf<() -> TextLayoutResult?>({ null })
    private var styledText = ""
    private var styledSpans = emptyList<MarkdownSpan>()

    fun modifier(colours: Colours) = Modifier
        .drawBehind {
            val layout = textLayout() ?: return@drawBehind
            for (span in shownSpans(layout)) {
                val style = span.style as? MarkdownStyle.PageLink ?: continue
                val isWhiteboard = style.page.kind == ItemKind.WHITEBOARD
                val colour = if (isWhiteboard) colours.ink else colours.noteLink
                for (line in lines(span, layout)) {
                    drawRoundRect(colour, line.topLeft, line.size, CornerRadius(5.dp.toPx()))
                }
            }
        }
        .pointerInput(this) {
            awaitEachGesture {
                val down = awaitFirstDown(pass = PointerEventPass.Initial)
                val open = linkAt(down.position) ?: return@awaitEachGesture
                val up = withTimeoutOrNull(viewConfiguration.longPressTimeoutMillis) {
                    waitForUpOrCancellation(PointerEventPass.Initial)
                }
                if (up != null) {
                    up.consume()
                    open()
                }
            }
        }

    private fun linkAt(position: Offset): (() -> Unit)? {
        val layout = textLayout() ?: return null
        return shownSpans(layout).firstNotNullOfOrNull { span ->
            val open = when (val style = span.style) {
                is MarkdownStyle.PageLink -> ({ openPage(style.page.id) })
                is MarkdownStyle.WebLink -> ({ openUrl(style.url) })
                else -> null
            }
            open.takeIf { it != null && lines(span, layout).any { line -> position in line } }
        }
    }

    private fun shownSpans(layout: TextLayoutResult): List<MarkdownSpan> {
        val text = layout.layoutInput.text.text
        if (text != styledText) {
            styledText = text
            styledSpans = spans(text)
        }
        return styledSpans
    }

    private fun lines(span: MarkdownSpan, layout: TextLayoutResult): List<Rect> {
        val start = span.startUtf16.toInt()
        val end = span.endUtf16.toInt()
        return (layout.getLineForOffset(start)..layout.getLineForOffset(end - 1)).map { line ->
            val first = maxOf(start, layout.getLineStart(line))
            val last = minOf(end, layout.getLineEnd(line, visibleEnd = true)) - 1
            Rect(
                layout.getBoundingBox(first).left,
                layout.getLineTop(line),
                layout.getBoundingBox(maxOf(first, last)).right,
                layout.getLineBottom(line),
            )
        }
    }
}
