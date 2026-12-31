package calepin.app

import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.dp
import calepin.core.ControlIcon
import calepin.core.Tool

@Composable
fun BoardScreen(state: BoardState) {
    Box {
        BoardCanvas(
            state,
            Modifier
                .fillMaxSize()
                .background(LocalColours.current.page)
                .pointerInput(state) { detectBoardGestures(state) },
        )
        BoardTools(
            state.tool,
            { state.tool = it },
            state::undo,
            state::redo,
            Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = 8.dp),
        )
    }
}

@Composable
fun BoardTools(
    tool: Tool,
    choose: (Tool) -> Unit,
    undo: () -> Unit,
    redo: () -> Unit,
    modifier: Modifier,
    lastButton: @Composable () -> Unit = {},
) {
    Row(
        modifier
            .floating(CircleShape, LocalColours.current)
            .padding(4.dp),
        Arrangement.spacedBy(4.dp),
    ) {
        BoardTool("Pen", ControlIcon.PEN, tool == Tool.PEN) { choose(Tool.PEN) }
        BoardTool("Eraser", ControlIcon.ERASER, tool == Tool.ERASER) { choose(Tool.ERASER) }
        BoardTool("Undo", ControlIcon.UNDO, isActive = false, undo)
        BoardTool("Redo", ControlIcon.REDO, isActive = false, redo)
        lastButton()
    }
}

@Composable
fun PenSwitch(isOn: Boolean, onClick: () -> Unit) {
    val colours = LocalColours.current
    ToolButton(
        if (isOn) "Stop drawing" else "Draw",
        ControlIcon.SKETCH,
        if (isOn) colours.page else colours.faint,
        if (isOn) colours.ink else Color.Transparent,
        onClick,
    )
}

@Composable
private fun BoardTool(label: String, icon: ControlIcon, isActive: Boolean, onClick: () -> Unit) {
    val colours = LocalColours.current
    val background = if (isActive) colours.selected else Color.Transparent
    ToolButton(label, icon, colours.ink, background, onClick)
}

@Composable
private fun ToolButton(
    label: String,
    icon: ControlIcon,
    colour: Color,
    background: Color,
    onClick: () -> Unit,
) {
    Box(
        Modifier
            .size(56.dp, 52.dp)
            .clip(CircleShape)
            .background(background)
            .clickable(onClick = onClick)
            .semantics { contentDescription = label },
        Alignment.Center,
    ) {
        Icon(icon, colour, 26.dp)
    }
}
