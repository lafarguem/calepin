package calepin.app

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import calepin.core.Destination
import calepin.core.Item
import calepin.core.ItemKind
import calepin.core.ListDirection
import calepin.core.Note
import calepin.core.Notebook
import calepin.core.Polyline
import calepin.core.Row
import calepin.core.StorageException

sealed interface PagePreview {
    class Line(val text: String) : PagePreview

    class Picture(val lines: List<Polyline>) : PagePreview

    companion object {
        val PICTURE_SIZE = DpSize(72.dp, 44.dp)
    }
}

sealed interface OpenedPage {
    class OfNote(val name: String, val note: Note) : OpenedPage

    class OfWhiteboard(val board: BoardState) : OpenedPage
}

class NotebookState(val notebook: Notebook) {
    var rows by mutableStateOf(emptyList<Row>())
        private set
    var recentlyDeletedRows by mutableStateOf(emptyList<Row>())
        private set
    var openedPage by mutableStateOf<OpenedPage?>(null)
        private set
    var search by mutableStateOf<SearchState?>(null)
        private set
    var failure by mutableStateOf<StorageException?>(null)
        private set
    val listPosition = LazyListState()
    val previews = mutableStateMapOf<String, PagePreview>()
    private val expandedFolderIds = mutableSetOf<String>()
    private val openedItems = mutableListOf<Item>()
    private var refreshPreviewOnClose: () -> Unit = {}

    init {
        refreshRows()
    }

    fun startSearch() {
        search = newSearch()
    }

    fun newSearch(): SearchState? {
        var created: SearchState? = null
        reportFailure { created = SearchState(notebook.search(), ::picture) }
        return created
    }

    fun closeSearch() {
        search = null
    }

    fun openFound(page: Item) = reportFailure {
        closeSearch()
        open(page)
    }

    fun activate(item: Item) = reportFailure {
        if (item.kind == ItemKind.FOLDER) {
            if (!expandedFolderIds.remove(item.id)) expandedFolderIds.add(item.id)
            refreshRows()
        } else {
            open(item)
        }
    }

    fun openLinkedPage(id: String) = reportFailure {
        refreshPreviewOnClose()
        notebook.item(id)?.let(::open)
    }

    fun close() = reportFailure {
        refreshPreviewOnClose()
        openedPage = null
        openedItems.removeAt(openedItems.lastIndex)
        if (openedItems.isNotEmpty()) open(openedItems.removeAt(openedItems.lastIndex))
    }

    fun create(kind: ItemKind, name: String, folderId: String?) = changeList {
        val item = notebook.createItem(kind, name, folderId)
        folderId?.let(expandedFolderIds::add)
        open(item)
    }

    fun rename(item: Item, name: String) = changeList {
        notebook.renameItem(item.id, name)
        previews.clear()
    }

    fun destinations(item: Item): List<Destination> = notebook.destinations(item.id)

    fun move(item: Item, destination: Destination) =
        changeList { notebook.moveItem(item.id, destination) }

    fun restore(item: Item) = changeList { notebook.restore(item.id) }

    fun delete(item: Item) = changeList {
        if (item.isDeleted) {
            notebook.deleteForever(item.id)
        } else {
            notebook.moveToRecentlyDeleted(item.id)
        }
    }

    fun save(note: Note, text: String) = reportFailure { note.setText(text) }

    fun dismissFailure() {
        failure = null
    }

    private fun changeList(change: () -> Unit) = reportFailure {
        change()
        refreshRows()
    }

    private fun refreshRows() {
        val lists = notebook.rowLists(expandedFolderIds.toList(), ListDirection.BOTTOM_UP)
        rows = lists.main
        recentlyDeletedRows = lists.recentlyDeleted
        listPosition.requestScrollToItem(
            listPosition.firstVisibleItemIndex,
            listPosition.firstVisibleItemScrollOffset,
        )
        for (row in rows + recentlyDeletedRows) {
            if (row.item.id !in previews) {
                opened(row.item)?.let { previews[row.item.id] = preview(it) }
            }
        }
    }

    private fun picture(whiteboard: Item): PagePreview? =
        previews[whiteboard.id] ?: opened(whiteboard)?.let(::preview)

    private fun open(item: Item) {
        val opened = opened(item) ?: return
        openedPage = opened
        openedItems.add(item)
        refreshPreviewOnClose = { previews[item.id] = preview(opened) }
    }

    private fun opened(item: Item): OpenedPage? = when (item.kind) {
        ItemKind.FOLDER -> null
        ItemKind.NOTE -> OpenedPage.OfNote(item.name, notebook.openNote(item.id))
        ItemKind.WHITEBOARD ->
            OpenedPage.OfWhiteboard(BoardState(notebook.openWhiteboard(item.id), ::reportFailure))
    }

    private fun preview(page: OpenedPage): PagePreview = when (page) {
        is OpenedPage.OfNote -> PagePreview.Line(page.note.firstLine())
        is OpenedPage.OfWhiteboard ->
            PagePreview.Picture(page.board.picture(PagePreview.PICTURE_SIZE))
    }

    private fun reportFailure(change: () -> Unit) {
        try {
            change()
        } catch (caught: StorageException) {
            failure = caught
        }
    }
}
