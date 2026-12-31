package calepin.app

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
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
    private val spans: () -> List<MarkdownSpan>,
    private val openPage: (String) -> Unit,
    private val openUrl: (String) -> Unit,
) {
    var textLayout: () -> TextLayoutResult? = { null }

    fun modifier(colours: Colours) = Modifier
        .drawBehind {
            for (span in spans()) {
                val style = span.style as? MarkdownStyle.PageLink ?: continue
                val isWhiteboard = style.page.kind == ItemKind.WHITEBOARD
                val colour = if (isWhiteboard) colours.ink else colours.noteLink
                for (line in lines(span)) {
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

    private fun linkAt(position: Offset): (() -> Unit)? = spans().firstNotNullOfOrNull { span ->
        val open = when (val style = span.style) {
            is MarkdownStyle.PageLink -> ({ openPage(style.page.id) })
            is MarkdownStyle.WebLink -> ({ openUrl(style.url) })
            else -> null
        }
        open.takeIf { it != null && lines(span).any { line -> line.contains(position) } }
    }

    private fun lines(span: MarkdownSpan): List<Rect> {
        val layout = textLayout() ?: return emptyList()
        val start = span.startUtf16.toInt()
        val end = span.endUtf16.toInt()
        if (end > layout.layoutInput.text.length) return emptyList()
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
