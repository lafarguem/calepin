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
import androidx.compose.foundation.text.input.rememberTextFieldState
import androidx.compose.material3.MaterialTheme
import androidx.compose.material3.Text
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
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
    fun results(query: String) = search.results(query)

    fun preview(result: SearchResult): PagePreview? = when (result.page.kind) {
        ItemKind.WHITEBOARD -> picture(result.page)
        else -> PagePreview.Line(result.line)
    }
}

@Composable
fun SearchScreen(search: SearchState, open: (Item) -> Unit) {
    val colours = LocalColours.current
    val query = rememberTextFieldState()
    val focus = remember { FocusRequester() }
    LaunchedEffect(search) { focus.requestFocus() }
    Column(Modifier.fillMaxSize().safeDrawingPadding()) {
        FoundPages(
            search,
            query.text.toString(),
            Modifier.weight(1f),
            PaddingValues(top = UNTOUCHABLE_TOP),
            open,
        ) {
            Text("Nothing found", Modifier.padding(24.dp, 16.dp), colours.faint)
        }
        SearchBar(Modifier.fillMaxWidth().padding(16.dp, 8.dp)) {
            BasicTextField(
                state = query,
                modifier = Modifier.weight(1f).focusRequester(focus),
                textStyle = MaterialTheme.typography.bodyLarge.copy(colours.ink, 16.sp),
                cursorBrush = SolidColor(colours.ink),
                lineLimits = TextFieldLineLimits.SingleLine,
            )
        }
    }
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
