package calepin.app

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.input.pointer.pointerInput
import calepin.core.Viewport

@Composable
fun BoardCanvas(state: BoardState) {
    val ink = MaterialTheme.colorScheme.onSurface
    Box(
        Modifier
            .fillMaxSize()
            .background(MaterialTheme.colorScheme.surface)
            .pointerInput(state) { detectBoardGestures(state) },
    ) {
        PathsCanvas(ink, { state.viewport }, { state.savedPaths.values })
        PathsCanvas(ink, { state.viewport }, { listOf(state.livePath) })
    }
}

@Composable
private fun PathsCanvas(ink: Color, viewport: () -> Viewport, paths: () -> Collection<Path>) {
    Canvas(Modifier.fillMaxSize().graphicsLayer()) {
        val pixelsPerDp = density
        val (zoom, offset) = viewport()
        withTransform({
            scale(pixelsPerDp, pixelsPerDp, Offset.Zero)
            translate(offset.x, offset.y)
            scale(zoom, zoom, Offset.Zero)
        }) {
            paths().forEach { drawPath(it, ink) }
        }
    }
}
