package calepin.app

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.spring
import androidx.compose.foundation.ScrollState
import androidx.compose.foundation.border
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxScope
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.relocation.BringIntoViewRequester
import androidx.compose.foundation.relocation.bringIntoViewRequester
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.InputTransformation
import androidx.compose.foundation.text.input.TextFieldBuffer
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.key
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.runtime.withFrameNanos
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawWithContent
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.graphics.drawscope.ContentDrawScope
import androidx.compose.ui.graphics.drawscope.clipRect
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.layout
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.TextRange
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import calepin.core.MarkdownStyle
import calepin.core.Tool
import calepin.core.caretBesideSketch
import calepin.core.newSketchInsertion
import calepin.core.sketchChosenByDeletion
import calepin.core.sketchLine
import kotlin.math.ceil
import kotlin.math.roundToInt
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

class NoteSketch(val board: BoardState, startHeight: Dp) {
    val shownHeight = Animatable(startHeight.value)
    var isLeaving = false
}

class NoteSketches(
    private val field: TextFieldState,
    private val state: NotebookState,
    private val rowHeight: Dp,
    private val scope: CoroutineScope,
    private val open: (String) -> BoardState,
) : InputTransformation {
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
    private val sketches = mutableMapOf<String, NoteSketch>()
    private var lastDrawn: BoardState? = null

    fun sketch(id: String) = sketches.getOrPut(id) {
        val board = open(id)
        NoteSketch(board, rowHeight * rowCount(board))
    }

    fun rowCount(id: String) = rowCount(sketch(id).board)

    fun laidOutHeight(id: String) = rowHeight * rowCount(id)

    fun isChosen(id: String): Boolean {
        val chosen = field.selection
        return !chosen.collapsed && field.text.indexOf(id) in chosen.min..<chosen.max
    }

    fun turnPenOn() {
        isPenOn = true
        if (shown.all { sketch(it).isLeaving }) add(field.selection.max)
    }

    fun turnPenOff() {
        isPenOn = false
        lastDrawn = null
        shown.forEach { sketch(it).board.settleSketch() }
        foldBlank(except = null)
    }

    fun removeBlank() {
        shown.filter(::isBlank).forEach(::remove)
    }

    fun addBelow(position: Offset, layout: TextLayoutResult) {
        val shownOffset = layout.getOffsetForPosition(position)
        val rowsAdded = shown.sumOf { id ->
            val passed = shownOffset - layout.layoutInput.text.indexOf(id) - id.length
            passed.coerceIn(0, rowCount(id) - 1)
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

    override fun TextFieldBuffer.transformInput() {
        val text = originalText.toString()
        if (changes.changeCount == 1 && changes.getRange(0).collapsed) {
            val deleted = changes.getOriginalRange(0)
            val chosen =
                sketchChosenByDeletion(text, deleted.min.toUInt(), deleted.max.toUInt())
            if (chosen != null) {
                revertAllChanges()
                selection = TextRange(chosen.startUtf16.toInt(), chosen.endUtf16.toInt())
                return
            }
        }
        if (selection.collapsed) {
            val caret = caretBesideSketch(
                asCharSequence().toString(),
                selection.start.toUInt(),
                originalSelection.start.toUInt(),
            )
            if (caret.toInt() != selection.start) selection = TextRange(caret.toInt())
        }
    }

    private fun add(cursor: Int) {
        val insertion = newSketchInsertion(field.text.toString(), cursor.toUInt())
        val start = insertion.startUtf16.toInt()
        sketches[insertion.sketch] = NoteSketch(open(insertion.sketch), startHeight = 0.dp)
        field.edit { replace(start, start, insertion.text) }
        added = insertion.sketch
        foldBlank(except = insertion.sketch)
    }

    private fun foldBlank(except: String?) {
        for (id in shown) {
            val sketch = sketch(id)
            if (id == except || sketch.isLeaving || !isBlank(id)) continue
            sketch.isLeaving = true
            scope.launch {
                sketch.shownHeight.animateTo(0f, spring(stiffness = SKETCH_STIFFNESS))
                remove(id)
            }
        }
    }

    private fun isBlank(id: String) = sketch(id).board.savedPaths.isEmpty()

    private fun remove(id: String) {
        val line = sketchLine(field.text.toString(), id) ?: return
        field.edit { replace(line.startUtf16.toInt(), line.endUtf16.toInt(), "") }
        sketches.remove(id)
    }

    private fun rowCount(board: BoardState) = ceil((board.sketchHeight + SKETCH_GAP * 2) / rowHeight).toInt()
}

private const val SKETCH_STIFFNESS = 500f
private val SKETCH_GAP = 8.dp

private class PlacedSketch(val id: String, val top: Float, val laidOutBottom: Float, val shift: Float)

private fun NoteSketches.placed(layout: TextLayoutResult?, density: Density): List<PlacedSketch> {
    val text = layout?.layoutInput?.text?.text ?: return emptyList()
    var shift = 0f
    return shown
        .map { it to text.indexOf(it) }
        .filter { (_, start) -> start >= 0 }
        .sortedBy { (_, start) -> start }
        .map { (id, start) ->
            val top = layout.getLineTop(layout.getLineForOffset(start))
            val laidOut = with(density) { laidOutHeight(id).toPx() }
            val shownHeight = sketch(id).shownHeight.value * density.density
            val shiftAbove = shift
            shift += shownHeight - laidOut
            PlacedSketch(id, top + shiftAbove, top + laidOut, shift)
        }
}

fun Modifier.movedBySketches(sketches: NoteSketches, textLayout: () -> TextLayoutResult?) =
    drawWithContent {
        val placed = sketches.placed(textLayout(), this)
        if (placed.all { it.shift == 0f }) {
            drawContent()
            return@drawWithContent
        }
        var sectionTop = -size.height
        var shift = 0f
        for (sketch in placed) {
            drawSection(sectionTop, sketch.laidOutBottom, shift)
            sectionTop = sketch.laidOutBottom
            shift = sketch.shift
        }
        drawSection(sectionTop, size.height * 2, shift)
    }

private fun ContentDrawScope.drawSection(top: Float, bottom: Float, shift: Float) {
    translate(top = shift) {
        clipRect(left = -size.width, top = top, right = size.width * 2, bottom = bottom) {
            this@drawSection.drawContent()
        }
    }
}

@Composable
fun BoxScope.SketchLayer(
    sketches: NoteSketches,
    scroll: ScrollState,
    textLayout: () -> TextLayoutResult?,
) {
    val density = LocalDensity.current
    val navigate: Navigate = { before, after, _ ->
        scroll.dispatchRawDelta((before.y - after.y) * density.density)
    }
    if (sketches.isPenOn) {
        Box(
            Modifier.matchParentSize().pointerInput(sketches) {
                detectTapOrNavigation(
                    tap = { tap -> textLayout()?.let { sketches.addBelow(tap, it) } },
                    navigate,
                    sketches::undo,
                )
            },
        )
    }
    for (id in sketches.shown) {
        key(id) { SketchCanvas(id, sketches, navigate, textLayout) }
    }
}

@Composable
private fun SketchCanvas(
    id: String,
    sketches: NoteSketches,
    navigate: Navigate,
    textLayout: () -> TextLayoutResult?,
) {
    val sketch = sketches.sketch(id)
    val board = sketch.board
    val density = LocalDensity.current
    val laidOutHeight = sketches.laidOutHeight(id)
    LaunchedEffect(laidOutHeight) {
        if (!sketch.isLeaving) {
            sketch.shownHeight.animateTo(
                laidOutHeight.value,
                spring(stiffness = SKETCH_STIFFNESS),
            )
        }
    }
    val requester = remember { BringIntoViewRequester() }
    val isAdded = sketches.added == id
    LaunchedEffect(isAdded) {
        if (isAdded) {
            snapshotFlow { textLayout()?.layoutInput?.text?.contains(id) == true }.first { it }
            withFrameNanos {}
            val height = with(density) { (laidOutHeight + PEN_BAR_SPACE).toPx() }
            requester.bringIntoView(Rect(0f, 0f, 1f, height))
        }
    }
    val colours = LocalColours.current
    val border by animateColorAsState(
        when {
            sketches.isChosen(id) -> colours.ink
            sketches.isPenOn -> colours.symbol
            else -> colours.symbol.copy(alpha = 0f)
        },
    )
    val drawing = if (sketches.isPenOn) {
        Modifier.pointerInput(board) {
            detectBoardGestures(board, navigate) { sketches.startDrawing(board) }
        }
    } else {
        Modifier
    }
    BoardCanvas(
        board,
        Modifier
            .layout { measurable, constraints ->
                val shown = sketch.shownHeight.value.coerceAtLeast(0f)
                val gap = minOf(SKETCH_GAP.value, shown / 4).dp.roundToPx()
                val height = shown.dp.roundToPx() - gap * 2
                val placeable =
                    measurable.measure(constraints.copy(minHeight = height, maxHeight = height))
                layout(placeable.width, height) {
                    val top = sketches.placed(textLayout(), density).find { it.id == id }?.top
                    placeable.place(0, (top?.roundToInt() ?: 0) + gap)
                }
            }
            .fillMaxWidth()
            .bringIntoViewRequester(requester)
            .semantics { contentDescription = "Sketch" }
            .border(1.dp, border, RoundedCornerShape(7.dp))
            .then(drawing),
    )
}
