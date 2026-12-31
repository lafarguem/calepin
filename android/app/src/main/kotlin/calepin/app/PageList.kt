package calepin.app

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row as RowLayout
import androidx.compose.foundation.layout.RowScope
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.LazyListScope
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import calepin.core.ControlIcon
import calepin.core.Row

@Composable
fun PageList(state: NotebookState) {
    var question by remember { mutableStateOf<Question?>(null) }
    var showsRecentlyDeleted by remember { mutableStateOf(false) }
    val ask = { asked: Question -> question = asked }
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        LazyColumn(
            modifier = Modifier.weight(1f),
            state = state.listPosition,
            reverseLayout = true,
            contentPadding = PaddingValues(top = UNTOUCHABLE_TOP),
        ) {
            itemRows(state.rows, state, ask)
            if (state.recentlyDeletedRows.isNotEmpty()) {
                if (showsRecentlyDeleted) itemRows(state.recentlyDeletedRows, state, ask)
                item { RecentlyDeletedHeader { showsRecentlyDeleted = !showsRecentlyDeleted } }
            }
        }
        SearchBar(Modifier.clickable(onClick = state::startSearch)) {
            Text("Search", color = LocalColours.current.faint, fontSize = 16.sp)
        }
        RowLayout(Modifier.fillMaxWidth(), Arrangement.SpaceAround) {
            for ((label, kind) in CREATED_KINDS) {
                CreateButton(label) { question = Question.NewItem(label, kind, folderId = null) }
            }
        }
    }
    question?.let { QuestionDialog(it, state, ask) { question = null } }
}

private fun LazyListScope.itemRows(
    rows: List<Row>,
    state: NotebookState,
    ask: (Question) -> Unit,
) {
    items(rows, key = { it.item.id }) { row ->
        ItemRow(
            row.item.name,
            state.previews[row.item.id],
            activate = { state.activate(row.item) },
            depth = row.depth.toInt(),
            pageCount = row.pageCount,
            showActions = { ask(Question.Actions(row)) },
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
private fun CreateButton(label: String, onClick: () -> Unit) {
    val faint = LocalColours.current.faint
    RowLayout(
        Modifier.clip(CircleShape).clickable(onClick = onClick).padding(12.dp, 14.dp),
        Arrangement.spacedBy(8.dp),
        Alignment.CenterVertically,
    ) {
        Icon(ControlIcon.PLUS, faint, 20.dp)
        Text(label, color = faint, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
    }
}

@Composable
fun SearchBar(modifier: Modifier, content: @Composable RowScope.() -> Unit) {
    val colours = LocalColours.current
    RowLayout(
        Modifier
            .padding(horizontal = 16.dp)
            .padding(top = 6.dp)
            .clip(CircleShape)
            .background(colours.side)
            .then(modifier)
            .fillMaxWidth()
            .padding(16.dp, 13.dp),
        Arrangement.spacedBy(12.dp),
        Alignment.CenterVertically,
    ) {
        Icon(ControlIcon.SEARCH, colours.faint, 20.dp)
        content()
    }
}
