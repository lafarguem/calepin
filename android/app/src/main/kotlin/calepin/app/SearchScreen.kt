package calepin.app

import androidx.compose.foundation.layout.Column
import androidx.compose.foundation.layout.PaddingValues
import androidx.compose.foundation.layout.fillMaxSize
import androidx.compose.foundation.layout.fillMaxWidth
import androidx.compose.foundation.layout.padding
import androidx.compose.foundation.layout.safeDrawingPadding
import androidx.compose.foundation.lazy.LazyColumn
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.text.BasicTextField
import androidx.compose.foundation.text.input.TextFieldLineLimits
import androidx.compose.foundation.text.input.TextFieldState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.derivedStateOf
import androidx.compose.runtime.getValue
import androidx.compose.runtime.remember
import androidx.compose.ui.Modifier
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.SolidColor
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import calepin.core.Item
import calepin.core.ItemKind
import calepin.core.Search
import calepin.core.SearchResult

class SearchState(private val search: Search, private val picture: (Item) -> PagePreview?) {
    val query = TextFieldState()
    val results by derivedStateOf { search.results(query.text.toString()) }

    fun preview(result: SearchResult): PagePreview? = when (result.page.kind) {
        ItemKind.WHITEBOARD -> picture(result.page)
        else -> PagePreview.Line(result.line)
    }
}

@Composable
fun SearchScreen(search: SearchState, open: (Item) -> Unit) {
    val colours = LocalColours.current
    val focus = remember { FocusRequester() }
    LaunchedEffect(search) { focus.requestFocus() }
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        LazyColumn(
            modifier = Modifier.weight(1f),
            reverseLayout = true,
            contentPadding = PaddingValues(top = UNTOUCHABLE_TOP),
        ) {
            items(search.results) { result ->
                val preview = remember(result) { search.preview(result) }
                ItemRow(result.page.name, preview, activate = { open(result.page) })
            }
            if (search.results.isEmpty()) {
                item { Text("Nothing found", Modifier.padding(24.dp, 16.dp), colours.faint) }
            }
        }
        SearchBar(Modifier.fillMaxWidth().padding(16.dp, 8.dp)) {
            BasicTextField(
                state = search.query,
                modifier = Modifier.weight(1f).focusRequester(focus),
                textStyle = MaterialTheme.typography.bodyLarge.copy(colours.ink, 16.sp),
                cursorBrush = SolidColor(colours.ink),
                lineLimits = TextFieldLineLimits.SingleLine,
            )
        }
    }
}
