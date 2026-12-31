package calepin.app

import androidx.compose.foundation.border
import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.height
import androidx.compose.foundation.layout.offset
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.shape.RoundedCornerShape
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
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.IntOffset
import androidx.compose.ui.unit.dp
import calepin.core.MarkdownStyle
import calepin.core.Tool
import calepin.core.newSketchInsertion
import calepin.core.sketchLine
import kotlin.math.ceil
import kotlin.math.roundToInt

class NoteSketches(
    private val field: TextFieldState,
    private val state: NotebookState,
    private val rowHeight: Dp,
    private val open: (String) -> BoardState,
) {
    var isPenOn by mutableStateOf(false)
        private set
    var tool by mutableStateOf(Tool.PEN)
    var added by mutableStateOf<String?>(null)
        private set
    val shown by derivedStateOf {
        state.notebook.markdownSpans(field.text.toString())
            .mapNotNull { (it.style as? MarkdownStyle.Sketch)?.sketch }
            .distinct()
    }
    private val boards = mutableMapOf<String, BoardState>()
    private var lastDrawn: BoardState? = null

    fun board(sketch: String) = boards.getOrPut(sketch) { open(sketch) }

    fun rowCount(sketch: String) = ceil(board(sketch).sketchHeight / rowHeight).toInt()

    fun turnPenOn() {
        isPenOn = true
        if (shown.isEmpty()) add(field.selection.max)
    }

    fun turnPenOff() {
        isPenOn = false
        lastDrawn = null
        removeBlank(except = null)
    }

    fun addBelow(position: Offset, layout: TextLayoutResult) {
        val shownOffset = layout.getOffsetForPosition(position)
        val rowsAdded = shown.sumOf { sketch ->
            val passed = shownOffset - layout.layoutInput.text.indexOf(sketch) - sketch.length
            passed.coerceIn(0, rowCount(sketch) - 1)
        }
        add(shownOffset - rowsAdded)
    }

    fun startDrawing(board: BoardState) {
        board.tool = tool
        lastDrawn = board
    }

    fun undo() {
        lastDrawn?.undo()
    }

    fun redo() {
        lastDrawn?.redo()
    }

    private fun add(cursor: Int) {
        val insertion = newSketchInsertion(field.text.toString(), cursor.toUInt())
        val start = insertion.startUtf16.toInt()
        field.edit { replace(start, start, insertion.text) }
        removeBlank(except = insertion.sketch)
        added = insertion.sketch
    }

    private fun removeBlank(except: String?) {
        for (sketch in shown) {
            if (sketch == except || board(sketch).savedPaths.isNotEmpty()) continue
            val line = sketchLine(field.text.toString(), sketch) ?: continue
            field.edit { replace(line.startUtf16.toInt(), line.endUtf16.toInt(), "") }
        }
    }
}

@Composable
fun BoxScope.SketchLayer(sketches: NoteSketches, textLayout: () -> TextLayoutResult?) {
    if (sketches.isPenOn) {
        Box(
            Modifier.matchParentSize().pointerInput(sketches) {
                awaitEachGesture {
                    val down = awaitFirstDown()
                    val up = waitForUpOrCancellation() ?: return@awaitEachGesture
                    val travelled = (up.position - down.position).getDistance()
                    val layout = textLayout()
                    if (layout != null && travelled < viewConfiguration.touchSlop) {
                        sketches.addBelow(up.position, layout)
                    }
                }
            },
        )
    }
    for (sketch in sketches.shown) {
        key(sketch) {
            val board = sketches.board(sketch)
            val requester = remember { BringIntoViewRequester() }
            val isAdded = sketches.added == sketch
            LaunchedEffect(isAdded) { if (isAdded) requester.bringIntoView() }
            val drawing = if (sketches.isPenOn) {
                Modifier
                    .border(1.dp, LocalColours.current.symbol, RoundedCornerShape(7.dp))
                    .pointerInput(board) {
                        detectBoardGestures(board) { sketches.startDrawing(board) }
                    }
            } else {
                Modifier
            }
            BoardCanvas(
                board,
                Modifier
                    .offset { IntOffset(0, top(sketch, textLayout()).roundToInt()) }
                    .fillMaxWidth()
                    .height(board.sketchHeight)
                    .bringIntoViewRequester(requester)
                    .semantics { contentDescription = "Sketch" }
                    .then(drawing),
            )
        }
    }
}

private fun top(sketch: String, layout: TextLayoutResult?): Float {
    val start = layout?.layoutInput?.text?.indexOf(sketch) ?: -1
    return if (layout == null || start < 0) 0f else layout.getLineTop(layout.getLineForOffset(start))
}
