package calepin.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.neverEqualPolicy
import androidx.compose.runtime.setValue
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import calepin.core.Board
import calepin.core.Outline
import calepin.core.Position
import calepin.core.Sample
import calepin.core.Tool
import calepin.core.viewportIdentity
import calepin.core.viewportToBoard
import calepin.core.viewportTransformed
import java.time.Duration

class BoardState(
    private val board: Board,
    private val reportFailure: (() -> Unit) -> Unit,
    private val sketchWidth: Dp? = null,
) {
    var tool by mutableStateOf(Tool.PEN)
    var viewport by mutableStateOf(viewportIdentity())
        private set
    var livePath by mutableStateOf(Path(), neverEqualPolicy())
        private set
    var sketchHeight by mutableStateOf(0.dp)
        private set
    val savedPaths = mutableStateMapOf<String, Path>()

    init {
        syncSavedPaths()
        if (sketchWidth != null) {
            viewport = board.sketchViewport(sketchWidth.value)
            settleSketch()
        }
    }

    fun picture(size: DpSize) = board.picture(size.width.value, size.height.value)

    fun touchDown(screen: Position, uptimeMillis: Long) =
        show(board.touchDown(tool, sample(screen, uptimeMillis)))

    fun touchMove(screen: Position, uptimeMillis: Long) =
        show(board.touchMove(sample(screen, uptimeMillis)))

    fun touchUp() {
        reportFailure(board::touchUp)
        clearLivePath()
    }

    fun touchCancel() {
        board.touchCancel()
        clearLivePath()
    }

    fun undo() {
        reportFailure(board::undo)
        syncSavedPaths()
        growSketch()
    }

    fun redo() {
        reportFailure(board::redo)
        syncSavedPaths()
        growSketch()
    }

    fun moveViewport(before: Position, after: Position, zoom: Float) {
        viewport = viewportTransformed(viewport, before, after, zoom)
    }

    fun settleSketch() {
        sketchHeight = board.sketchHeight(viewport, 0f).dp
    }

    private fun growSketch() {
        if (sketchWidth != null) {
            sketchHeight = board.sketchHeight(viewport, sketchHeight.value).dp
        }
    }

    private fun sample(screen: Position, uptimeMillis: Long) =
        Sample(viewportToBoard(viewport, screen), Duration.ofMillis(uptimeMillis))

    private fun show(outlines: List<Outline>) {
        livePath = livePath.apply { add(outlines) }
        syncSavedPaths()
        growSketch()
    }

    private fun clearLivePath() {
        livePath = Path()
        syncSavedPaths()
    }

    private fun syncSavedPaths() {
        val ids = board.strokeIds().toSet()
        savedPaths.keys.retainAll(ids)
        for (id in ids - savedPaths.keys) {
            savedPaths[id] = Path().apply { add(board.strokeOutlines(id)) }
        }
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
