package calepin.app

import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.ExperimentalMaterial3Api
import androidx.compose.material3.ModalBottomSheet
import androidx.compose.material3.OutlinedTextField
import androidx.compose.material3.SheetValue
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.material3.rememberBottomSheetState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import calepin.core.Item
import calepin.core.ItemKind
import calepin.core.Row
import kotlinx.coroutines.launch

sealed interface Question {
    data object Create : Question

    data object Sync : Question

    data object TypedKey : Question

    class NewItem(val label: String, val kind: ItemKind, val folderId: String?) : Question

    class NewName(val item: Item) : Question

    class Actions(val row: Row) : Question

    class MoveTo(val item: Item) : Question

    class Delete(val item: Item, val text: String) : Question
}

@Composable
fun QuestionDialog(
    question: Question,
    state: NotebookState,
    ask: (Question) -> Unit,
    export: () -> Unit,
    close: () -> Unit,
) {
    val context = LocalContext.current
    when (question) {
        is Question.Create -> ActionSheet(close) {
            createActions(folderId = null, ask) +
                Action("Sync") { ask(Question.Sync) } +
                Action("Export as Markdown", export)
        }
        is Question.Sync -> SyncDialog(state, ask, close)
        is Question.TypedKey -> TextDialog(
            "Sync with another device",
            "Recovery key",
            suggestion = "",
            confirmLabel = "Join",
            save = state::joinSync,
            close = close,
        )
        is Question.NewItem -> TextDialog(
            question.label,
            "Name",
            suggestion = "",
            save = { state.create(question.kind, it, question.folderId) },
            close = close,
        )
        is Question.NewName -> TextDialog(
            "Rename",
            "Name",
            question.item.name,
            save = { state.rename(question.item, it) },
            close = close,
        )
        is Question.Actions -> ActionSheet(close) {
            actions(question.row, state, ask, share = { share(question.row.item, state, context) })
        }
        is Question.MoveTo -> ActionSheet(close) {
            state.destinations(question.item).map { destination ->
                Action(destination.path) { state.move(question.item, destination) }
            }
        }
        is Question.Delete -> AlertDialog(
            onDismissRequest = close,
            text = { Text(question.text) },
            confirmButton = {
                TextButton(
                    onClick = {
                        state.delete(question.item)
                        close()
                    },
                ) { Text("Delete") }
            },
            dismissButton = { TextButton(onClick = close) { Text("Cancel") } },
        )
    }
}

class Action(val label: String, val run: () -> Unit)

private fun createActions(folderId: String?, ask: (Question) -> Unit): List<Action> =
    listOf(
        "New note" to ItemKind.NOTE,
        "New whiteboard" to ItemKind.WHITEBOARD,
        "New folder" to ItemKind.FOLDER,
    ).map { (label, kind) -> Action(label) { ask(Question.NewItem(label, kind, folderId)) } }

private fun actions(
    row: Row,
    state: NotebookState,
    ask: (Question) -> Unit,
    share: () -> Unit,
): List<Action> {
    val item = row.item
    val delete = {
        val text = row.deletionQuestion
        if (text == null) state.delete(item) else ask(Question.Delete(item, text))
    }
    if (item.isDeleted) {
        return listOf(
            Action("Restore") { state.restore(item) },
            Action("Delete forever", delete),
        )
    }
    return buildList {
        if (item.kind == ItemKind.FOLDER) {
            addAll(createActions(item.id, ask))
        }
        add(Action("Rename") { ask(Question.NewName(item)) })
        if (item.kind != ItemKind.FOLDER) {
            add(Action("History") { state.showHistory(item) })
            add(Action("Share", share))
        }
        if (state.destinations(item).isNotEmpty()) {
            add(Action("Move to…") { ask(Question.MoveTo(item)) })
        }
        add(Action("Delete", delete))
    }
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
fun ActionSheet(close: () -> Unit, actions: () -> List<Action>) {
    val shown = remember { actions() }
    val scope = rememberCoroutineScope()
    val sheet = rememberBottomSheetState(
        SheetValue.Hidden,
        enabledValues = setOf(SheetValue.Hidden, SheetValue.Expanded),
    )
    ModalBottomSheet(
        onDismissRequest = close,
        modifier = Modifier.padding(top = UNTOUCHABLE_TOP),
        sheetState = sheet,
        containerColor = LocalColours.current.page,
        dragHandle = null,
    ) {
        LazyColumn(contentPadding = PaddingValues(vertical = 12.dp)) {
            items(shown) { action ->
                Text(
                    action.label,
                    Modifier
                        .fillMaxWidth()
                        .clickable(enabled = sheet.targetValue != SheetValue.Hidden) {
                            scope.launch {
                                sheet.hide()
                                close()
                                action.run()
                            }
                        }
                        .padding(24.dp, 14.dp),
                    color = LocalColours.current.ink,
                    fontSize = 17.sp,
                    letterSpacing = 0.sp,
                )
            }
        }
    }
}

@Composable
private fun TextDialog(
    title: String,
    label: String,
    suggestion: String,
    confirmLabel: String = "Save",
    save: (String) -> Unit,
    close: () -> Unit,
) {
    val name = rememberTextFieldState(suggestion)
    AlertDialog(
        onDismissRequest = close,
        title = { Text(title) },
        text = {
            OutlinedTextField(
                state = name,
                label = { Text(label) },
                lineLimits = TextFieldLineLimits.SingleLine,
            )
        },
        confirmButton = {
            TextButton(
                enabled = name.text.isNotEmpty(),
                onClick = {
                    save(name.text.toString())
                    close()
                },
            ) { Text(confirmLabel) }
        },
        dismissButton = { TextButton(onClick = close) { Text("Cancel") } },
    )
}
