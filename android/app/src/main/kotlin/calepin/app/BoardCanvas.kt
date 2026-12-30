package calepin.app

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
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
    Box(
        Modifier
            .fillMaxSize()
            .background(Color.White)
            .pointerInput(state) { detectBoardGestures(state) },
    ) {
        PathsCanvas({ state.viewport }, { state.savedPaths.values })
        PathsCanvas({ state.viewport }, { listOf(state.livePath) })
    }
}

@Composable
private fun PathsCanvas(viewport: () -> Viewport, paths: () -> Collection<Path>) {
    Canvas(Modifier.fillMaxSize().graphicsLayer()) {
        val pixelsPerDp = density
        val (zoom, offset) = viewport()
        withTransform({
            scale(pixelsPerDp, pixelsPerDp, Offset.Zero)
            translate(offset.x, offset.y)
            scale(zoom, zoom, Offset.Zero)
        }) {
            paths().forEach { drawPath(it, Color.Black) }
        }
    }
}
