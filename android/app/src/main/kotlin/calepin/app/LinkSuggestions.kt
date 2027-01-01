package calepin.app

import androidx.compose.animation.AnimatedContent
import androidx.compose.animation.SizeTransform
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.togetherWith
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.heightIn
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.runtime.Composable
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.unit.dp
import calepin.core.linkDraft
import calepin.core.linkToPageNamed

@Composable
fun LinkSuggestions(field: TextFieldState, state: NotebookState) {
    val draft by remember(field) {
        derivedStateOf {
            val cursor = field.selection
            if (cursor.collapsed) linkDraft(field.text.toString(), cursor.end.toUInt()) else null
        }
    }
    AnimatedContent(
        draft,
        transitionSpec = { fadeIn() togetherWith fadeOut() using SizeTransform(clip = false) },
        contentKey = { it != null },
    ) { shown ->
        val search = remember(field) { state.newSearch() }
        if (shown == null || search == null) return@AnimatedContent
        FoundPages(
            search,
            shown.query,
            Modifier
                .padding(8.dp)
                .floating(RoundedCornerShape(14.dp), LocalColours.current)
                .clip(RoundedCornerShape(14.dp))
                .heightIn(max = 210.dp),
            PaddingValues(),
            open = { page ->
                if (draft == shown) {
                    field.edit {
                        val link = linkToPageNamed(page.name)
                        val start = shown.startUtf16.toInt()
                        replace(start, selection.end, link)
                        placeCursorBeforeCharAt(start + link.length)
                    }
                }
            },
            nothingFound = {},
        )
    }
}
