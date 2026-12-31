package calepin.app

import androidx.activity.compose.BackHandler
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.BoxWithConstraints
import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.foundation.verticalScroll
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.rememberCoroutineScope
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TileMode
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import calepin.core.Note
import calepin.core.linkDraft
import calepin.core.linkToPageNamed
import kotlin.math.ceil

private val NOTE_MARGIN = 22.dp
val PEN_BAR_SPACE = 76.dp

@Composable
fun NoteScreen(name: String, note: Note, state: NotebookState) {
    val field = remember(note) { TextFieldState(note.text()) }
    LaunchedEffect(field) {
        snapshotFlow { field.text.toString() }.collect { state.save(note, it) }
    }
    val uriHandler = LocalUriHandler.current
    val links = remember(field) {
        NoteLinks(state.notebook::markdownSpans, state::openLinkedPage) { url ->
            try {
                uriHandler.openUri(url)
            } catch (_: IllegalArgumentException) {
                // WHY: Android throws when no app can open the address the user typed
            }
        }
    }
    val colours = LocalColours.current
    val textStyle = MaterialTheme.typography.bodyLarge.copy(
        color = colours.ink,
        fontSize = 17.sp,
        lineHeight = 1.5.em,
        letterSpacing = 0.sp,
    )
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        BoxWithConstraints(Modifier.weight(1f)) {
            val screenHeight = maxHeight
            val sketchWidth = maxWidth - NOTE_MARGIN * 2
            val focus = LocalFocusManager.current
            val rowHeight = with(LocalDensity.current) { textStyle.fontSize.toDp() * 1.5f }
            val scope = rememberCoroutineScope()
            val scroll = rememberScrollState()
            val sketches = remember(field, sketchWidth, rowHeight) {
                NoteSketches(field, state, rowHeight, scope) { state.openSketch(note, it, sketchWidth) }
            }
            LaunchedEffect(sketches) { sketches.removeBlank() }
            BackHandler(enabled = sketches.isPenOn) {
                sketches.removeBlank()
                state.save(note, field.text.toString())
                state.close()
            }
            Column(
                Modifier
                    .verticalScroll(scroll, enabled = !sketches.isPenOn)
                    .padding(horizontal = NOTE_MARGIN)
                    .padding(bottom = PEN_BAR_SPACE),
            ) {
                Text(
                    name,
                    Modifier.padding(top = 52.dp, bottom = 14.dp),
                    style = textStyle.copy(
                        fontSize = 28.sp,
                        lineHeight = 1.2.em,
                        fontWeight = FontWeight.SemiBold,
                    ),
                )
                Box {
                    BasicTextField(
                        state = field,
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(min = screenHeight)
                            .movedBySketches(sketches) { links.textLayout() }
                            .then(remember(links, colours) { links.modifier(colours) }),
                        textStyle = textStyle,
                        cursorBrush = caretBrush(colours.ink, rowHeight),
                        onTextLayout = { links.textLayout = it },
                        inputTransformation = sketches,
                        outputTransformation = remember(sketches, colours) {
                            MarkdownStyling(
                                state.notebook::markdownSpans,
                                sketches::rowCount,
                                colours,
                            )
                        },
                    )
                    SketchLayer(sketches, scroll) { links.textLayout() }
                }
            }
            PenBar(
                sketches,
                turnPenOn = {
                    focus.clearFocus()
                    sketches.turnPenOn()
                },
                Modifier.align(Alignment.BottomEnd).padding(4.dp),
            )
        }
        LinkSuggestions(field, state)
    }
}

@Composable
private fun LinkSuggestions(field: TextFieldState, state: NotebookState) {
    val draft = remember(field) {
        derivedStateOf {
            val cursor = field.selection
            if (cursor.collapsed) linkDraft(field.text.toString(), cursor.end.toUInt()) else null
        }
    }.value ?: return
    val search = remember(field) { state.newSearch() } ?: return
    FoundPages(
        search,
        draft.query,
        Modifier
            .padding(8.dp)
            .floating(RoundedCornerShape(14.dp), LocalColours.current)
            .clip(RoundedCornerShape(14.dp))
            .heightIn(max = 210.dp),
        PaddingValues(),
        open = { page ->
            field.edit {
                val link = linkToPageNamed(page.name)
                val start = draft.startUtf16.toInt()
                replace(start, selection.end, link)
                placeCursorBeforeCharAt(start + link.length)
            }
        },
        nothingFound = {},
    )
}

// WHY: Compose draws the caret as tall as the line, which is much taller than the letters
@Composable
private fun caretBrush(colour: Color, rowHeight: Dp): Brush {
    val rowHeightPx = with(LocalDensity.current) { ceil(rowHeight.toPx()) }
    return Brush.verticalGradient(
        0.12f to Color.Transparent,
        0.12f to colour,
        0.88f to colour,
        0.88f to Color.Transparent,
        endY = rowHeightPx,
        tileMode = TileMode.Repeated,
    )
}
