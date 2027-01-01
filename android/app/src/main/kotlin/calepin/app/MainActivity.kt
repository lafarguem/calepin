package calepin.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.BackHandler
import androidx.activity.compose.setContent
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.ui.Modifier
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.lifecycle.repeatOnLifecycle
import calepin.core.Notebook
import kotlin.time.Duration.Companion.seconds
import kotlinx.coroutines.delay

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        val state = runCatching { NotebookState(Notebook.open(filesDir.path)) }
        setContent {
            CalepinTheme {
                state.fold(
                    onSuccess = { NotebookScreen(it) },
                    onFailure = { Text(it.message.orEmpty(), Modifier.safeDrawingPadding()) },
                )
            }
        }
    }
}

private data class ShownScreen(val history: PageHistory?, val page: OpenedPage?)

@Composable
private fun NotebookScreen(state: NotebookState) {
    KeepSyncing(state)
    BackHandler(enabled = state.openedPage != null, onBack = state::close)
    SlidingScreens(
        ShownScreen(state.history, state.openedPage),
        depth = { if (it.history == null && it.page == null) 0 else 1 },
    ) { (history, page) ->
        when {
            history != null -> HistoryScreen(history, state)
            page is OpenedPage.OfNote -> NoteScreen(page.name, page.note, state)
            page is OpenedPage.OfWhiteboard -> BoardScreen(page.board)
            else -> PageList(state)
        }
    }
    state.failure?.let { failure ->
        AlertDialog(
            onDismissRequest = state::dismissFailure,
            confirmButton = { TextButton(onClick = state::dismissFailure) { Text("OK") } },
            text = { Text(failure.message.orEmpty()) },
        )
    }
}

@Composable
private fun KeepSyncing(state: NotebookState) {
    val lifecycle = LocalLifecycleOwner.current.lifecycle
    LaunchedEffect(state.recoveryKey) {
        if (state.recoveryKey == null) return@LaunchedEffect
        lifecycle.repeatOnLifecycle(Lifecycle.State.STARTED) {
            try {
                while (state.sync()) delay(3.seconds)
            } finally {
                state.syncInBackground()
            }
        }
    }
}
