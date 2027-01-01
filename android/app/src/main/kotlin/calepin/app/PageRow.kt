package calepin.app

import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.Animatable
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.lazy.LazyItemScope
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.zIndex
import calepin.core.Row

@Composable
fun LazyItemScope.PageRow(
    row: Row,
    state: NotebookState,
    drag: RowDrag,
    ask: (Question) -> Unit,
) {
    val showActions = { ask(Question.Actions(row)) }
    val isDragged = drag.draggedId == row.item.id
    val isTarget = drag.destination?.folderId == row.item.id
    val colours = LocalColours.current
    val haptics = LocalHapticFeedback.current
    val lift by animateFloatAsState(if (isDragged) 1f else 0f)
    val settlingPx = remember { Animatable(0f) }
    LaunchedEffect(isDragged) {
        if (isDragged) {
            snapshotFlow { drag.distancePx }.collect(settlingPx::snapTo)
        } else {
            settlingPx.animateTo(0f)
        }
    }
    val target by animateColorAsState(
        if (isTarget) colours.selected else colours.selected.copy(alpha = 0f),
    )
    val background = if (lift > 0f) {
        Modifier.floating(RoundedCornerShape(14.dp), colours, lift)
    } else {
        Modifier.background(target)
    }
    ItemRow(
        row.item.name,
        state.previews[row.item.id],
        activate = { state.activate(row.item) },
        depth = row.depth.toInt(),
        pageCount = row.pageCount,
        isDragged = isDragged,
        modifier = Modifier
            .animateItem()
            .semantics { onLongClick("Actions") { showActions().let { true } } }
            .draggableRow(
                row,
                drag,
                haptics,
                move = { state.move(row.item, it) },
                tap = { state.activate(row.item) },
                showActions,
            )
            .zIndex(lift)
            .graphicsLayer {
                translationY = if (isDragged) drag.distancePx else settlingPx.value
                scaleX = 1f - 0.08f * lift
                scaleY = scaleX
            }
            .then(background),
    )
}
