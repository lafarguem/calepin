package calepin.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.AlertDialog
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import calepin.core.Board
import calepin.core.Tool

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        val state = runCatching { BoardState(Board.open(filesDir.path)) }
        setContent {
            state.fold(
                onSuccess = { BoardScreen(it) },
                onFailure = { Text(it.message.orEmpty(), Modifier.safeDrawingPadding()) },
            )
        }
    }
}

@Composable
private fun BoardScreen(state: BoardState) {
    Box {
        BoardCanvas(state)
        Row(Modifier.align(Alignment.BottomCenter).safeDrawingPadding()) {
            ToolChip(state, Tool.PEN, "Pen")
            ToolChip(state, Tool.ERASER, "Eraser")
            TextButton(onClick = state::undo) { Text("Undo") }
            TextButton(onClick = state::redo) { Text("Redo") }
        }
    }
    state.saveFailure?.let { failure ->
        val dismiss = { state.saveFailure = null }
        AlertDialog(
            onDismissRequest = dismiss,
            confirmButton = { TextButton(onClick = dismiss) { Text("OK") } },
            text = { Text(failure.message.orEmpty()) },
        )
    }
}

@Composable
private fun ToolChip(state: BoardState, tool: Tool, label: String) {
    FilterChip(
        selected = state.tool == tool,
        onClick = { state.tool = tool },
        label = { Text(label) },
    )
}
