package calepin.app

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.calculateCentroid
import androidx.compose.foundation.gestures.calculateZoom
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.isSpecified
import androidx.compose.ui.input.pointer.AwaitPointerEventScope
import androidx.compose.ui.input.pointer.PointerInputChange
import androidx.compose.ui.input.pointer.PointerInputScope
import androidx.compose.ui.input.pointer.positionChange
import androidx.compose.ui.unit.Density
import calepin.core.Position

private const val TAP_MILLIS = 250L

suspend fun PointerInputScope.detectBoardGestures(state: BoardState, onPress: () -> Unit = {}) =
    awaitEachGesture {
        val down = awaitFirstDown()
        onPress()
        state.touchDown(toPosition(down.position), down.uptimeMillis)
        val secondFinger = drawUntilSecondFinger(state)
        if (secondFinger == null) {
            state.touchUp()
        } else {
            state.touchCancel()
            navigateUntilRelease(state, secondFinger.uptimeMillis)
        }
    }

private suspend fun AwaitPointerEventScope.drawUntilSecondFinger(
    state: BoardState,
): PointerInputChange? {
    while (true) {
        val changes = awaitPointerEvent().changes
        changes.forEach { it.consume() }
        val pressed = changes.filter { it.pressed }
        val finger = pressed.firstOrNull() ?: return null
        if (pressed.size > 1) return pressed.last()
        finger.historical.forEach { state.touchMove(toPosition(it.position), it.uptimeMillis) }
        state.touchMove(toPosition(finger.position), finger.uptimeMillis)
    }
}

private suspend fun AwaitPointerEventScope.navigateUntilRelease(
    state: BoardState,
    startMillis: Long,
) {
    var travelled = 0f
    while (true) {
        val event = awaitPointerEvent()
        travelled += event.changes.maxOf { it.positionChange().getDistance() }
        if (event.changes.none { it.pressed }) {
            val elapsed = event.changes.first().uptimeMillis - startMillis
            if (elapsed < TAP_MILLIS && travelled < viewConfiguration.touchSlop) state.undo()
            return
        }
        val before = event.calculateCentroid(useCurrent = false)
        val after = event.calculateCentroid(useCurrent = true)
        if (before.isSpecified && after.isSpecified) {
            state.moveViewport(toPosition(before), toPosition(after), event.calculateZoom())
        }
    }
}

private fun Density.toPosition(offset: Offset) = Position(offset.x / density, offset.y / density)
