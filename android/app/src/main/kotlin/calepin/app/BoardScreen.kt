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
fun BoardScreen(state: BoardState, isReadOnly: Boolean = false) {
    Box {
        BoardCanvas(
            state,
            Modifier
                .fillMaxSize()
                .background(LocalColours.current.page)
                .pointerInput(state) {
                    if (isReadOnly) {
                        detectNavigation(state::moveViewport)
                    } else {
                        detectBoardGestures(state, state::moveViewport)
                    }
                },
        )
        if (isReadOnly) return@Box
        Row(
            Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = 8.dp)
                .floating(CircleShape, LocalColours.current)
                .padding(4.dp),
        ) {
            ToolButtons(state)
        }
    }
}

@Composable
fun PenBar(ink: BoardState, isOn: Boolean, turn: (on: Boolean) -> Unit, modifier: Modifier) {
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
                Row { ToolButtons(ink) }
            }
            ToolButton(
                if (isOn) "Stop drawing" else "Draw",
                ControlIcon.SKETCH,
                icon,
                background,
            ) { turn(!isOn) }
        }
    }
}

@Composable
private fun ToolButtons(board: BoardState) {
    val choices = listOf(
        Triple("Pen", ControlIcon.PEN, Tool.PEN),
        Triple("Eraser", ControlIcon.ERASER, Tool.ERASER),
        Triple("Select", ControlIcon.SELECT, Tool.SELECT),
    )
    for ((label, icon, tool) in choices) {
        BoardTool(label, icon, board.tool == tool) { board.choose(tool) }
    }
    BoardTool("Undo", ControlIcon.UNDO, isActive = false, board::undo)
    BoardTool("Redo", ControlIcon.REDO, isActive = false, board::redo)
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
            .size(50.dp, 52.dp)
            .clip(CircleShape)
            .background(background)
            .clickable(onClick = onClick)
            .semantics { contentDescription = label },
        Alignment.Center,
    ) {
        Icon(icon, colour, 26.dp)
    }
}
