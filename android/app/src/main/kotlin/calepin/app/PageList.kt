package calepin.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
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
import calepin.core.Page
import calepin.core.PageKind

private class Naming(val title: String, val suggestion: String, val save: (String) -> Unit)

@Composable
fun PageList(state: NotebookState) {
    var naming by remember { mutableStateOf<Naming?>(null) }
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        LazyColumn(
            modifier = Modifier.weight(1f),
            reverseLayout = true,
            contentPadding = PaddingValues(top = UNTOUCHABLE_TOP),
        ) {
            items(state.pages, key = Page::id) { page ->
                PageRow(
                    page,
                    state.previews[page.id],
                    open = { state.open(page) },
                    rename = {
                        naming = Naming("Rename", page.name) { state.rename(page, it) }
                    },
                )
            }
        }
        Row(
            Modifier.fillMaxWidth().padding(top = 6.dp),
            Arrangement.SpaceAround,
        ) {
            CreateButton("Note") {
                naming = Naming("New note", "") { state.create(PageKind.NOTE, it) }
            }
            CreateButton("Whiteboard") {
                naming = Naming("New whiteboard", "") { state.create(PageKind.WHITEBOARD, it) }
            }
        }
    }
    naming?.let { NameDialog(it) { naming = null } }
}

@Composable
private fun CreateButton(label: String, onClick: () -> Unit) {
    val faint = LocalColours.current.faint
    Row(
        Modifier.clip(CircleShape).clickable(onClick = onClick).padding(16.dp, 14.dp),
        Arrangement.spacedBy(8.dp),
        Alignment.CenterVertically,
    ) {
        Icon(ControlIcon.PLUS, faint, 20.dp)
        Text(label, color = faint, fontSize = 16.sp, fontWeight = FontWeight.SemiBold)
    }
}

@Composable
private fun NameDialog(naming: Naming, close: () -> Unit) {
    val name = rememberTextFieldState(naming.suggestion)
    AlertDialog(
        onDismissRequest = close,
        title = { Text(naming.title) },
        text = {
            OutlinedTextField(
                state = name,
                label = { Text("Name") },
                lineLimits = TextFieldLineLimits.SingleLine,
            )
        },
        confirmButton = {
            TextButton(
                enabled = name.text.isNotEmpty(),
                onClick = {
                    naming.save(name.text.toString())
                    close()
                },
            ) { Text("Save") }
        },
        dismissButton = { TextButton(onClick = close) { Text("Cancel") } },
    )
}
