package calepin.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import calepin.core.Board
import calepin.core.FormerSketch
import calepin.core.Note
import calepin.core.Outline
import calepin.core.Position
import calepin.core.Sample
import calepin.core.StrokePlacement
import calepin.core.TextLayout
import calepin.core.Tool
import calepin.core.Viewport
import calepin.core.viewportIdentity
import calepin.core.viewportToBoard
import calepin.core.viewportTransformed
import java.time.Duration

class BoardState(
    private val board: Board,
    private val reportFailure: (() -> Unit) -> Unit,
) {
    var tool by mutableStateOf(Tool.PEN)
        private set
    var viewport by mutableStateOf(viewportIdentity())
        private set
    var livePath by mutableStateOf(Path(), neverEqualPolicy())
        private set
    var placements by mutableStateOf(emptyList<StrokePlacement>())
        private set
    var selectionLine by mutableStateOf(emptyList<Position>())
        private set
    var bottom by mutableStateOf(0.dp)
        private set
    private val savedPaths = mutableMapOf<String, Path>()
    private var widthForInk = 0f

    init {
        refresh()
        refreshBottom()
    }

    fun path(strokeId: String) = savedPaths.getOrPut(strokeId) {
        Path().apply { add(board.strokeOutlinesFromItsStart(strokeId)) }
    }

    fun choose(chosen: Tool) {
        tool = chosen
        clearSelection()
    }

    fun clearSelection() {
        board.clearSelection()
        refresh()
    }

    fun picture(size: DpSize) = board.picture(size.width.value, size.height.value)

    fun touchDown(screen: Position, uptimeMillis: Long) =
        show(board.touchDown(tool, sample(screen, uptimeMillis)))

    fun touchMove(screen: Position, uptimeMillis: Long) =
        show(board.touchMove(sample(screen, uptimeMillis)))

    fun touchUp() {
        reportFailure(board::touchUp)
        clearLivePath()
        refreshBottom()
    }

    fun touchCancel() {
        reportFailure(board::touchCancel)
        clearLivePath()
    }

    fun undo() = change(board::undo)

    fun redo() = change(board::redo)

    fun adopt(sketch: FormerSketch, note: Note, top: Dp) =
        change { note.adoptSketch(board, sketch.id, top.value) }

    fun layOut(text: TextLayout) {
        if (text.widthForInk != widthForInk) {
            widthForInk = text.widthForInk
            savedPaths.clear()
        }
        change { board.layOutText(text) }
    }

    fun showReceivedChanges() = change(board::refresh)

    fun moveViewport(before: Position, after: Position, zoom: Float) {
        viewport = viewportTransformed(viewport, before, after, zoom)
    }

    fun showAt(left: Dp, top: Dp) {
        viewport = Viewport(1f, Position(left.value, top.value))
    }

    private fun change(change: () -> Unit) {
        reportFailure(change)
        refresh()
        refreshBottom()
    }

    private fun sample(screen: Position, uptimeMillis: Long) =
        Sample(viewportToBoard(viewport, screen), Duration.ofMillis(uptimeMillis))

    private fun show(outlines: List<Outline>) {
        livePath = livePath.apply { add(outlines) }
        refresh()
    }

    private fun clearLivePath() {
        livePath = Path()
        refresh()
    }

    private fun refresh() {
        placements = board.strokePlacements()
        selectionLine = board.selectionLine()
    }

    private fun refreshBottom() {
        bottom = board.bottom().dp
    }
}

private fun Path.add(outlines: List<Outline>) {
    for (outline in outlines) {
        val start = outline.vertices.first()
        moveTo(start.x, start.y)
        for (vertex in outline.vertices.drop(1)) {
            lineTo(vertex.x, vertex.y)
        }
        close()
    }
}
