package calepin.app

import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import calepin.core.Note

@Composable
fun NoteScreen(name: String, note: Note, save: (String) -> Unit) {
    val field = remember(note) { TextFieldState(note.text()) }
    LaunchedEffect(field) {
        snapshotFlow { field.text.toString() }.collect(save)
    }
    val colours = LocalColours.current
    val textStyle = MaterialTheme.typography.bodyLarge.copy(
        color = colours.ink,
        fontSize = 17.sp,
        lineHeight = 1.5.em,
        letterSpacing = 0.sp,
    )
    BoxWithConstraints(Modifier.fillMaxSize().safeDrawingPadding()) {
        val screenHeight = maxHeight
        Column(Modifier.verticalScroll(rememberScrollState()).padding(horizontal = 22.dp)) {
            Text(
                name,
                Modifier.padding(top = 52.dp, bottom = 14.dp),
                style = textStyle.copy(
                    fontSize = 28.sp,
                    lineHeight = 1.2.em,
                    fontWeight = FontWeight.SemiBold,
                ),
            )
            BasicTextField(
                state = field,
                modifier = Modifier.fillMaxWidth().heightIn(min = screenHeight),
                textStyle = textStyle,
                cursorBrush = SolidColor(colours.ink),
                outputTransformation = remember(colours) { MarkdownStyling(colours) },
            )
        }
    }
}
