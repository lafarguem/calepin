package calepin.app

import androidx.activity.compose.BackHandler
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row as RowLayout
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.clearText
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.graphicsLayer
import androidx.compose.ui.platform.LocalHapticFeedback
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.onLongClick
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.compose.ui.zIndex
import calepin.core.ControlIcon
import calepin.core.Row

@Composable
fun PageList(state: NotebookState) {
    var question by remember { mutableStateOf<Question?>(null) }
    var showsRecentlyDeleted by remember { mutableStateOf(false) }
    val drag = remember(state) { RowDrag(state) }
    val query = rememberTextFieldState()
    val isSearching by remember { derivedStateOf { query.text.isNotBlank() } }
    val search = remember(isSearching) { if (isSearching) state.newSearch() else null }
    BackHandler(enabled = isSearching) { query.clearText() }
    val ask = { asked: Question -> question = asked }
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        if (search == null) {
            LazyColumn(
                modifier = Modifier.weight(1f),
                state = state.listPosition,
                reverseLayout = true,
                contentPadding = PaddingValues(top = UNTOUCHABLE_TOP),
            ) {
                itemRows(state.rows, state, drag, ask)
                if (state.recentlyDeletedRows.isNotEmpty()) {
                    if (showsRecentlyDeleted) itemRows(state.recentlyDeletedRows, state, drag, ask)
                    item { RecentlyDeletedHeader { showsRecentlyDeleted = !showsRecentlyDeleted } }
                }
            }
        } else {
            FoundPages(
                search,
                query.text.toString(),
                Modifier.weight(1f),
                PaddingValues(top = UNTOUCHABLE_TOP),
                state::activate,
            ) {
                Text("Nothing found", Modifier.padding(24.dp, 16.dp), LocalColours.current.faint)
            }
        }
        RowLayout(
            Modifier.padding(16.dp, 8.dp),
            Arrangement.spacedBy(8.dp),
            Alignment.CenterVertically,
        ) {
            SearchField(query, Modifier.weight(1f))
            CreateButton { question = Question.Create }
        }
    }
    question?.let { QuestionDialog(it, state, ask) { question = null } }
}

private fun LazyListScope.itemRows(
    rows: List<Row>,
    state: NotebookState,
    drag: RowDrag,
    ask: (Question) -> Unit,
) {
    items(rows, key = { it.item.id }) { row ->
        val showActions = { ask(Question.Actions(row)) }
        val isDragged = drag.draggedId == row.item.id
        val isTarget = drag.destination?.folderId == row.item.id
        val colours = LocalColours.current
        val haptics = LocalHapticFeedback.current
        val scale by animateFloatAsState(if (isDragged) 0.92f else 1f)
        val background = when {
            isDragged -> Modifier.floating(RoundedCornerShape(14.dp), colours)
            isTarget -> Modifier.background(colours.selected)
            else -> Modifier
        }
        ItemRow(
            row.item.name,
            state.previews[row.item.id],
            activate = { state.activate(row.item) },
            depth = row.depth.toInt(),
            pageCount = row.pageCount,
            isDragged = isDragged,
            modifier = Modifier
                .semantics { onLongClick("Actions") { showActions().let { true } } }
                .draggableRow(
                    row,
                    drag,
                    haptics,
                    move = { state.move(row.item, it) },
                    tap = { state.activate(row.item) },
                    showActions,
                )
                .zIndex(if (isDragged) 1f else 0f)
                .graphicsLayer {
                    if (isDragged) translationY = drag.distancePx
                    scaleX = scale
                    scaleY = scale
                }
                .then(background),
        )
    }
}

@Composable
private fun RecentlyDeletedHeader(onClick: () -> Unit) {
    Text(
        "Recently deleted",
        Modifier.fillMaxWidth().clickable(onClick = onClick).padding(24.dp, 16.dp),
        color = LocalColours.current.faint,
        fontSize = 14.sp,
    )
}

@Composable
private fun CreateButton(onClick: () -> Unit) {
    val colours = LocalColours.current
    Box(
        Modifier
            .size(48.dp)
            .clip(CircleShape)
            .background(colours.side)
            .clickable(onClick = onClick)
            .semantics { contentDescription = "Create" },
        Alignment.Center,
    ) {
        Icon(ControlIcon.PLUS, colours.ink, 22.dp)
    }
}
