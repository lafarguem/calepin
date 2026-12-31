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

typealias Navigate = (before: Position, after: Position, zoom: Float) -> Unit

suspend fun PointerInputScope.detectBoardGestures(
    state: BoardState,
    navigate: Navigate,
    onPress: () -> Unit = {},
) = awaitEachGesture {
    val down = awaitFirstDown()
    onPress()
    state.touchDown(toPosition(down.position), down.uptimeMillis)
    val secondFinger = drawUntilSecondFinger(state)
    if (secondFinger == null) {
        state.touchUp()
    } else {
        state.touchCancel()
        navigateUntilRelease(navigate, state::undo, secondFinger.uptimeMillis)
    }
}

suspend fun PointerInputScope.detectTapOrNavigation(
    tap: (Offset) -> Unit,
    navigate: Navigate,
    undo: () -> Unit,
) = awaitEachGesture {
    val down = awaitFirstDown()
    var travelled = 0f
    while (true) {
        val changes = awaitPointerEvent().changes
        travelled += changes.maxOf { it.positionChange().getDistance() }
        val pressed = changes.filter { it.pressed }
        if (pressed.isEmpty()) {
            if (travelled < viewConfiguration.touchSlop) tap(down.position)
            return@awaitEachGesture
        }
        if (pressed.size > 1) {
            navigateUntilRelease(navigate, undo, pressed.last().uptimeMillis)
            return@awaitEachGesture
        }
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
    navigate: Navigate,
    undo: () -> Unit,
    startMillis: Long,
) {
    var travelled = 0f
    while (true) {
        val event = awaitPointerEvent()
        travelled += event.changes.maxOf { it.positionChange().getDistance() }
        if (event.changes.none { it.pressed }) {
            val elapsed = event.changes.first().uptimeMillis - startMillis
            if (elapsed < TAP_MILLIS && travelled < viewConfiguration.touchSlop) undo()
            return
        }
        val before = event.calculateCentroid(useCurrent = false)
        val after = event.calculateCentroid(useCurrent = true)
        if (before.isSpecified && after.isSpecified) {
            navigate(toPosition(before), toPosition(after), event.calculateZoom())
        }
    }
}

private fun Density.toPosition(offset: Offset) = Position(offset.x / density, offset.y / density)
