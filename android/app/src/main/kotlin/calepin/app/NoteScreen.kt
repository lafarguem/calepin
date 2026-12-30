package calepin.app

import androidx.compose.foundation.layout.BoxWithConstraints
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
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.remember
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.TextUnit
import androidx.compose.ui.unit.dp
import calepin.core.Note

@Composable
fun NoteScreen(note: Note, save: (String) -> Unit) {
    val field = remember(note) { TextFieldState(note.text()) }
    LaunchedEffect(field) {
        snapshotFlow { field.text.toString() }.collect(save)
    }
    val colors = MaterialTheme.colorScheme
    BoxWithConstraints(Modifier.fillMaxSize().safeDrawingPadding()) {
        BasicTextField(
            state = field,
            modifier = Modifier
                .verticalScroll(rememberScrollState())
                .heightIn(min = maxHeight)
                .fillMaxWidth()
                .padding(start = 16.dp, top = UNTOUCHABLE_TOP, end = 16.dp, bottom = 16.dp),
            textStyle = MaterialTheme.typography.bodyLarge.copy(
                color = colors.onSurface,
                lineHeight = TextUnit.Unspecified,
            ),
            cursorBrush = SolidColor(colors.primary),
            outputTransformation = remember(colors) { MarkdownStyling(colors) },
        )
    }
}
