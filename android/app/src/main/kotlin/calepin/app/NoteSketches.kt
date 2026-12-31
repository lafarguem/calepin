package calepin.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.IntOffset
import calepin.core.MarkdownStyle
import calepin.core.newSketchInsertion
import calepin.core.sketchLine
import kotlin.math.roundToInt

class NoteSketches(
    private val field: TextFieldState,
    private val state: NotebookState,
    private val open: (String) -> BoardState,
) {
    var active by mutableStateOf<String?>(null)
        private set
    val shown by derivedStateOf {
        state.notebook.markdownSpans(field.text.toString())
            .mapNotNull { (it.style as? MarkdownStyle.Sketch)?.sketch }
            .distinct()
    }
    private val boards = mutableMapOf<String, BoardState>()

    fun board(sketch: String) = boards.getOrPut(sketch) { open(sketch) }

    fun add() {
        val cursor = field.selection.max.toUInt()
        val insertion = newSketchInsertion(field.text.toString(), cursor)
        val start = insertion.startUtf16.toInt()
        field.edit { replace(start, start, insertion.text) }
        activate(insertion.sketch)
    }

    fun activate(sketch: String?) {
        val left = active
        active = sketch
        if (left != null && left != sketch && board(left).savedPaths.isEmpty()) remove(left)
    }

    private fun remove(sketch: String) {
        val line = sketchLine(field.text.toString(), sketch) ?: return
        field.edit { replace(line.startUtf16.toInt(), line.endUtf16.toInt(), "") }
    }
}

@Composable
fun SketchLayer(
    sketches: NoteSketches,
    textLayout: () -> TextLayoutResult?,
    activate: (String) -> Unit,
) {
    for (sketch in sketches.shown) {
        key(sketch) {
            val board = sketches.board(sketch)
            val isActive = sketches.active == sketch
            val requester = remember { BringIntoViewRequester() }
            LaunchedEffect(isActive) { if (isActive) requester.bringIntoView() }
            val touch = if (isActive) {
                Modifier.pointerInput(board) { detectBoardGestures(board) }
            } else {
                Modifier.clickable(interactionSource = null, indication = null) { activate(sketch) }
            }
            BoardCanvas(
                board,
                Modifier
                    .offset { IntOffset(0, top(sketch, textLayout()).roundToInt()) }
                    .fillMaxWidth()
                    .height(board.sketchHeight)
                    .bringIntoViewRequester(requester)
                    .semantics { contentDescription = "Sketch" }
                    .then(touch),
            )
        }
    }
}

private fun top(sketch: String, layout: TextLayoutResult?): Float {
    val start = layout?.layoutInput?.text?.indexOf(sketch) ?: -1
    return if (layout == null || start < 0) 0f else layout.getLineTop(layout.getLineForOffset(start))
}
