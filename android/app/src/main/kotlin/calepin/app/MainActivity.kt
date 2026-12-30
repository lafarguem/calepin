package calepin.app

import android.os.Bundle
import androidx.activity.ComponentActivity
import androidx.activity.compose.setContent
import androidx.activity.enableEdgeToEdge
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.material3.FilterChip
import androidx.compose.material3.Text
import androidx.compose.material3.TextButton
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import calepin.core.Tool

class MainActivity : ComponentActivity() {
    override fun onCreate(savedInstanceState: Bundle?) {
        super.onCreate(savedInstanceState)
        enableEdgeToEdge()
        setContent { BoardScreen() }
    }
}

@Composable
private fun BoardScreen() {
    val state = remember { BoardState() }
    Box {
        BoardCanvas(state)
        Row(Modifier.align(Alignment.BottomCenter).safeDrawingPadding()) {
            ToolChip(state, Tool.PEN, "Pen")
            ToolChip(state, Tool.ERASER, "Eraser")
            TextButton(onClick = state::undo) { Text("Undo") }
            TextButton(onClick = state::redo) { Text("Redo") }
        }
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
