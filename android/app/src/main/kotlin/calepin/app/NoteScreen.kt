package calepin.app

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
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.runtime.snapshotFlow
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Brush
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.TileMode
import androidx.compose.ui.input.pointer.pointerInput
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalFocusManager
import androidx.compose.ui.platform.LocalUriHandler
import androidx.compose.ui.platform.LocalWindowInfo
import androidx.compose.ui.text.TextLayoutResult
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.em
import androidx.compose.ui.unit.sp
import calepin.core.LineExtent
import calepin.core.Note
import calepin.core.TextLayout
import calepin.core.lineRangesUtf16
import calepin.core.linkDraft
import calepin.core.linkToPageNamed
import calepin.core.textEdit
import kotlin.math.ceil
import kotlinx.coroutines.flow.filterNotNull
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.launch

private val NOTE_MARGIN = 22.dp
private val PEN_BAR_SPACE = 76.dp

@Composable
fun NoteScreen(name: String, note: Note, state: NotebookState, isReadOnly: Boolean = false) {
    val colours = LocalColours.current
    val textStyle = MaterialTheme.typography.bodyLarge.copy(
        color = colours.ink,
        fontSize = 17.sp,
        lineHeight = 1.5.em,
        letterSpacing = 0.sp,
    )
    val density = LocalDensity.current
    val lineHeight = with(density) { ceil((textStyle.fontSize * 1.5f).toPx()).toDp() }
    val saved = remember(note) { note.textWithEmptyLinesForSketches(lineHeight.value) }
    val field = remember(note) { TextFieldState(saved.text) }
    val ink = remember(note) { state.openInk(note) }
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
    val inkWidth = with(density) { LocalWindowInfo.current.containerSize.width.toDp() } - NOTE_MARGIN
    LaunchedEffect(field) {
        val layouts = snapshotFlow { links.textLayout() }.filterNotNull()
        val first = layouts.first()
        for (sketch in saved.sketches) {
            val line = first.getLineForOffset(sketch.startUtf16.toInt())
            ink.adopt(sketch, note, with(density) { first.getLineTop(line).toDp() })
        }
        launch { snapshotFlow { field.text.toString() }.collect { state.save(note, it) } }
        layouts.collect { layout ->
            val text = field.text.toString()
            if (text == layout.layoutInput.text.text) {
                state.save(note, text)
                ink.layOut(layout.forInk(inkWidth, density))
            }
        }
    }
    LaunchedEffect(field) {
        state.receivedChanges.collect {
            state.save(note, field.text.toString())
            state.refreshedText(note)?.let { field.replaceText(it) }
            ink.showReceivedChanges()
        }
    }
    var isPenOn by remember(note) { mutableStateOf(false) }
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        BoxWithConstraints(Modifier.weight(1f)) {
            val screenHeight = maxHeight
            val focus = LocalFocusManager.current
            val scroll = rememberScrollState()
            Box(Modifier.verticalScroll(scroll, enabled = !isPenOn)) {
                Column(Modifier.padding(horizontal = NOTE_MARGIN).padding(bottom = PEN_BAR_SPACE)) {
                    Text(
                        name,
                        Modifier
                            .onSizeChanged {
                                ink.showAt(NOTE_MARGIN, with(density) { it.height.toDp() })
                            }
                            .padding(top = 52.dp, bottom = 14.dp),
                        style = textStyle.copy(
                            fontSize = 28.sp,
                            lineHeight = 1.2.em,
                            fontWeight = FontWeight.SemiBold,
                        ),
                    )
                    BasicTextField(
                        state = field,
                        readOnly = isReadOnly,
                        modifier = Modifier
                            .fillMaxWidth()
                            .heightIn(min = maxOf(screenHeight, ink.bottom + screenHeight / 2))
                            .then(remember(links, colours) { links.modifier(colours) }),
                        textStyle = textStyle,
                        cursorBrush = caretBrush(colours.ink, lineHeight),
                        onTextLayout = { links.textLayout = it },
                        outputTransformation = remember(colours) {
                            MarkdownStyling(state.notebook::markdownSpans, colours)
                        },
                    )
                }
                val drawing = Modifier.pointerInput(ink) {
                    detectBoardGestures(
                        ink,
                        navigate = { before, after, _ ->
                            scroll.dispatchRawDelta((before.y - after.y) * this.density)
                        },
                    )
                }
                BoardCanvas(ink, Modifier.matchParentSize().then(if (isPenOn) drawing else Modifier))
            }
            if (!isReadOnly) {
                PenBar(
                    ink,
                    isPenOn,
                    turn = { on ->
                        isPenOn = on
                        if (on) focus.clearFocus() else ink.clearSelection()
                    },
                    Modifier.align(Alignment.BottomEnd).padding(4.dp),
                )
            }
        }
        LinkSuggestions(field, state)
    }
}

private fun TextFieldState.replaceText(newText: String) {
    val change = textEdit(text.toString(), newText)
    if (text.toString() != newText) {
        edit { replace(change.startUtf16.toInt(), change.endUtf16.toInt(), change.replacement) }
    }
}

private fun TextLayoutResult.forInk(width: Dp, density: Density) = with(density) {
    val lines = lineRangesUtf16(layoutInput.text.text).map { line ->
        LineExtent(
            top = getLineTop(getLineForOffset(line.startUtf16.toInt())).toDp().value,
            bottom = getLineBottom(getLineForOffset(line.endUtf16.toInt())).toDp().value,
        )
    }
    TextLayout(
        lines = lines,
        widthForInk = width.value,
        narrowestWidthForInk = width.value,
    )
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
private fun caretBrush(colour: Color, lineHeight: Dp): Brush {
    val lineHeightPx = with(LocalDensity.current) { lineHeight.toPx() }
    return Brush.verticalGradient(
        0.12f to Color.Transparent,
        0.12f to colour,
        0.88f to colour,
        0.88f to Color.Transparent,
        endY = lineHeightPx,
        tileMode = TileMode.Repeated,
    )
}
