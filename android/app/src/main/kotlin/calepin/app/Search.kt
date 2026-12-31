package calepin.app

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.Row
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.remember
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import calepin.core.ControlIcon
import calepin.core.Item
import calepin.core.ItemKind
import calepin.core.Search
import calepin.core.SearchResult

class SearchState(private val search: Search, private val picture: (Item) -> PagePreview?) {
    fun results(query: String) = search.results(query)

    fun preview(result: SearchResult): PagePreview? = when (result.page.kind) {
        ItemKind.WHITEBOARD -> picture(result.page)
        else -> PagePreview.Line(result.line)
    }
}

@Composable
fun SearchField(query: TextFieldState, modifier: Modifier) {
    val colours = LocalColours.current
    val textStyle = MaterialTheme.typography.bodyLarge.copy(colours.ink, 16.sp)
    BasicTextField(
        state = query,
        modifier = modifier,
        textStyle = textStyle,
        cursorBrush = SolidColor(colours.ink),
        lineLimits = TextFieldLineLimits.SingleLine,
        decorator = { textField ->
            Row(
                Modifier.background(colours.side, CircleShape).padding(16.dp, 13.dp),
                Arrangement.spacedBy(12.dp),
                Alignment.CenterVertically,
            ) {
                Icon(ControlIcon.SEARCH, colours.faint, 20.dp)
                Box(Modifier.weight(1f)) {
                    if (query.text.isEmpty()) Text("Search", style = textStyle, color = colours.faint)
                    textField()
                }
            }
        },
    )
}

@Composable
fun FoundPages(
    search: SearchState,
    query: String,
    modifier: Modifier,
    contentPadding: PaddingValues,
    open: (Item) -> Unit,
    nothingFound: @Composable () -> Unit,
) {
    val results = remember(search, query) { search.results(query) }
    LazyColumn(modifier, reverseLayout = true, contentPadding = contentPadding) {
        items(results) { result ->
            val preview = remember(result) { search.preview(result) }
            ItemRow(result.page.name, preview, activate = { open(result.page) })
        }
        if (results.isEmpty()) {
            item { nothingFound() }
        }
    }
}
