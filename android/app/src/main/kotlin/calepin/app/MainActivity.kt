package calepin.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import calepin.core.Notebook

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val state = runCatching { NotebookState(Notebook.open(filesDir.path)) }
        setContent {
            state.fold(
                onSuccess = { NotebookScreen(it) },
                onFailure = { Text(it.message.orEmpty(), Modifier.safeDrawingPadding()) },
            )
        }
    }
}

@Composable
private fun NotebookScreen(state: NotebookState) {
    BackHandler(enabled = state.openedPage != null, onBack = state::close)
    when (val page = state.openedPage) {
        is OpenedPage.OfNote -> NoteScreen(page.note) { state.save(page.note, it) }
        is OpenedPage.OfWhiteboard -> BoardScreen(page.board)
        null -> PageList(state)
    }
    state.failure?.let { failure ->
        AlertDialog(
            onDismissRequest = state::dismissFailure,
            confirmButton = { TextButton(onClick = state::dismissFailure) { Text("OK") } },
            text = { Text(failure.message.orEmpty()) },
        )
    }
}
