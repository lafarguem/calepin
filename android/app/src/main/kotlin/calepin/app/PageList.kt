package calepin.app

import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Button
import androidx.compose.material3.ListItem
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.Modifier
import androidx.compose.ui.unit.dp
import calepin.core.Page
import calepin.core.PageKind

// WHY: touch does not work on the top centimetre of the owner's phone
val UNTOUCHABLE_TOP = 64.dp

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
                    open = { state.open(page) },
                    rename = {
                        naming = Naming("Rename", page.name) { state.rename(page, it) }
                    },
                )
            }
        }
        Row(Modifier.fillMaxWidth(), Arrangement.SpaceEvenly) {
            Button(onClick = {
                naming = Naming("New note", "") { state.create(PageKind.NOTE, it) }
            }) { Text("New note") }
            Button(onClick = {
                naming = Naming("New whiteboard", "") { state.create(PageKind.WHITEBOARD, it) }
            }) { Text("New whiteboard") }
        }
    }
    naming?.let { NameDialog(it) { naming = null } }
}

@Composable
private fun PageRow(page: Page, open: () -> Unit, rename: () -> Unit) {
    ListItem(
        modifier = Modifier.combinedClickable(
            onClick = open,
            onLongClickLabel = "Rename",
            onLongClick = rename,
        ),
        supportingContent = {
            Text(if (page.kind == PageKind.NOTE) "Note" else "Whiteboard")
        },
    ) { Text(page.name) }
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
