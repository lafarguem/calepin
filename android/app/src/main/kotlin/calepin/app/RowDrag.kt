package calepin.app

import androidx.compose.foundation.gestures.awaitEachGesture
import androidx.compose.foundation.gestures.awaitFirstDown
import androidx.compose.foundation.gestures.drag
import androidx.compose.foundation.gestures.waitForUpOrCancellation
import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableFloatStateOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.hapticfeedback.HapticFeedback
import androidx.compose.ui.hapticfeedback.HapticFeedbackType
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.input.pointer.positionChange
import calepin.core.Destination
import calepin.core.Row
import kotlin.math.abs

private const val DRAG_DELAY_MILLIS = 200L

class RowDrag(private val state: NotebookState) {
    var draggedId by mutableStateOf<String?>(null)
        private set
    var destination by mutableStateOf<Destination?>(null)
        private set
    var distancePx by mutableFloatStateOf(0f)
        private set
    private var destinations = emptyList<Destination>()

    fun start(row: Row) {
        draggedId = row.item.id
        destinations = if (row.item.isDeleted) emptyList() else state.destinations(row.item)
    }

    fun moveBy(px: Float, touchedYPx: Float) {
        distancePx += px
        val target = state.listPosition.rowKeyAt(draggedId, touchedYPx)
        val row = state.rows.find { it.item.id == target }
        destination = row?.let { destinations.find { it.folderId == row.dropFolderId } }
    }

    fun stop() {
        draggedId = null
        destination = null
        distancePx = 0f
    }
}

private fun LazyListState.rowKeyAt(draggedId: String?, touchedYPx: Float): Any? {
    val rows = layoutInfo.visibleItemsInfo
    val dragged = rows.find { it.key == draggedId } ?: return null
    val aboveListBottomPx = dragged.offset + dragged.size - touchedYPx
    return rows.find { aboveListBottomPx >= it.offset && aboveListBottomPx < it.offset + it.size }
        ?.key
}

fun Modifier.draggableRow(
    row: Row,
    drag: RowDrag,
    haptics: HapticFeedback,
    move: (Destination) -> Unit,
    tap: () -> Unit,
    showActions: () -> Unit,
) = pointerInput(row) {
    awaitEachGesture {
        val down = awaitFirstDown(requireUnconsumed = false)
        val held = withTimeoutOrNull(DRAG_DELAY_MILLIS) { waitForUpOrCancellation() ?: Unit }
        if (held != null) return@awaitEachGesture
        haptics.performHapticFeedback(HapticFeedbackType.LongPress)
        drag.start(row)
        var furthestPx = 0f
        var destination: Destination? = null
        val isReleased = try {
            drag(down.id) { change ->
                drag.moveBy(change.positionChange().y, change.position.y)
                furthestPx = maxOf(furthestPx, abs(drag.distancePx))
                change.consume()
            }
        } finally {
            destination = drag.destination
            drag.stop()
        }
        if (!isReleased) return@awaitEachGesture
        val release = currentEvent.changes.first()
        release.consume()
        val heldMillis = release.uptimeMillis - down.uptimeMillis
        when {
            furthestPx >= viewConfiguration.touchSlop -> destination?.let(move)
            heldMillis < viewConfiguration.longPressTimeoutMillis -> tap()
            else -> showActions()
        }
    }
}
