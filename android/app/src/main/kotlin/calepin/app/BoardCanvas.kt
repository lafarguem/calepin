package calepin.app

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathEffect
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.drawscope.translate
import androidx.compose.ui.graphics.drawscope.withTransform
import androidx.compose.ui.graphics.graphicsLayer

private val SELECTION_DASHES = floatArrayOf(5f, 4f)

@Composable
fun BoardCanvas(state: BoardState, modifier: Modifier) {
    val colours = LocalColours.current
    Box(modifier) {
        ViewportCanvas(state) {
            for ((id, position) in state.placements) {
                translate(position.x, position.y) { drawPath(state.path(id), colours.ink) }
            }
        }
        ViewportCanvas(state) {
            drawPath(state.livePath, colours.ink)
            val zoom = state.viewport.scale
            val dashes = SELECTION_DASHES.map { it / zoom }.toFloatArray()
            val line = Path().apply {
                state.selectionLine.forEachIndexed { index, (x, y) ->
                    if (index == 0) moveTo(x, y) else lineTo(x, y)
                }
            }
            val style = Stroke(1.5f / zoom, pathEffect = PathEffect.dashPathEffect(dashes))
            drawPath(line, colours.faint, style = style)
        }
    }
}

@Composable
private fun ViewportCanvas(state: BoardState, draw: DrawScope.() -> Unit) {
    Canvas(Modifier.fillMaxSize().graphicsLayer()) {
        val pixelsPerDp = density
        val (zoom, offset) = state.viewport
        withTransform({
            scale(pixelsPerDp, pixelsPerDp, Offset.Zero)
            translate(offset.x, offset.y)
            scale(zoom, zoom, Offset.Zero)
        }) {
            draw()
        }
    }
}
