package calepin.app

import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.navigationBarsPadding
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.size
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.runtime.Composable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.dropShadow
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.shadow.Shadow
import androidx.compose.ui.semantics.contentDescription
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.unit.DpOffset
import androidx.compose.ui.unit.dp
import calepin.core.ControlIcon
import calepin.core.Tool

@Composable
fun BoardScreen(state: BoardState) {
    Box {
        BoardCanvas(state)
        BoardTools(
            state,
            Modifier
                .align(Alignment.BottomCenter)
                .navigationBarsPadding()
                .padding(bottom = 8.dp),
        )
    }
}

@Composable
private fun BoardTools(state: BoardState, modifier: Modifier) {
    val colours = LocalColours.current
    Row(
        modifier
            .dropShadow(
                CircleShape,
                Shadow(16.dp, Color.Black.copy(alpha = 0.13f), offset = DpOffset(0.dp, 4.dp)),
            )
            .background(colours.page, CircleShape)
            .border(1.dp, colours.line, CircleShape)
            .padding(4.dp),
        Arrangement.spacedBy(4.dp),
    ) {
        BoardTool("Pen", ControlIcon.PEN, state.tool == Tool.PEN) { state.tool = Tool.PEN }
        BoardTool("Eraser", ControlIcon.ERASER, state.tool == Tool.ERASER) {
            state.tool = Tool.ERASER
        }
        BoardTool("Undo", ControlIcon.UNDO, isActive = false, state::undo)
        BoardTool("Redo", ControlIcon.REDO, isActive = false, state::redo)
    }
}

@Composable
private fun BoardTool(label: String, icon: ControlIcon, isActive: Boolean, onClick: () -> Unit) {
    val colours = LocalColours.current
    Box(
        Modifier
            .size(64.dp, 52.dp)
            .clip(CircleShape)
            .background(if (isActive) colours.selected else Color.Transparent)
            .clickable(onClick = onClick)
            .semantics { contentDescription = label },
        Alignment.Center,
    ) {
        Icon(icon, colours.ink, 26.dp)
    }
}
