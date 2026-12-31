package calepin.app

import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateFloatAsState
import androidx.compose.animation.expandHorizontally
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.shrinkHorizontally
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.runtime.getValue
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.graphicsLayer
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
                .pointerInput(state) { detectBoardGestures(state, state::moveViewport) },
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
private fun BoardTools(
    tool: Tool,
    choose: (Tool) -> Unit,
    undo: () -> Unit,
    redo: () -> Unit,
    modifier: Modifier,
) {
    Row(modifier.floating(CircleShape, LocalColours.current).padding(4.dp)) {
        ToolButtons(tool, choose, undo, redo)
    }
}

@Composable
fun PenBar(sketches: NoteSketches, turnPenOn: () -> Unit, modifier: Modifier) {
    val isOn = sketches.isPenOn
    val colours = LocalColours.current
    val barAlpha by animateFloatAsState(if (isOn) 1f else 0f)
    val icon by animateColorAsState(if (isOn) colours.page else colours.faint)
    val background by animateColorAsState(if (isOn) colours.ink else colours.ink.copy(alpha = 0f))
    Box(modifier) {
        Box(
            Modifier
                .matchParentSize()
                .graphicsLayer { alpha = barAlpha }
                .floating(CircleShape, colours),
        )
        Row(Modifier.padding(4.dp)) {
            AnimatedVisibility(
                visible = isOn,
                enter = expandHorizontally(expandFrom = Alignment.Start) + fadeIn(),
                exit = shrinkHorizontally(shrinkTowards = Alignment.Start) + fadeOut(),
            ) {
                Row {
                    ToolButtons(
                        sketches.tool,
                        { sketches.tool = it },
                        sketches::undo,
                        sketches::redo,
                    )
                }
            }
            ToolButton(
                if (isOn) "Stop drawing" else "Draw",
                ControlIcon.SKETCH,
                icon,
                background,
                if (isOn) sketches::turnPenOff else turnPenOn,
            )
        }
    }
}

@Composable
private fun ToolButtons(
    tool: Tool,
    choose: (Tool) -> Unit,
    undo: () -> Unit,
    redo: () -> Unit,
) {
    BoardTool("Pen", ControlIcon.PEN, tool == Tool.PEN) { choose(Tool.PEN) }
    BoardTool("Eraser", ControlIcon.ERASER, tool == Tool.ERASER) { choose(Tool.ERASER) }
    BoardTool("Undo", ControlIcon.UNDO, isActive = false, undo)
    BoardTool("Redo", ControlIcon.REDO, isActive = false, redo)
}

@Composable
private fun BoardTool(label: String, icon: ControlIcon, isActive: Boolean, onClick: () -> Unit) {
    val colours = LocalColours.current
    val background by animateColorAsState(
        if (isActive) colours.selected else colours.selected.copy(alpha = 0f),
    )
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
            .size(58.dp, 52.dp)
            .clip(CircleShape)
            .background(background)
            .clickable(onClick = onClick)
            .semantics { contentDescription = label },
        Alignment.Center,
    ) {
        Icon(icon, colour, 26.dp)
    }
}
