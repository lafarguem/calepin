package calepin.app

import androidx.compose.foundation.lazy.LazyListState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import calepin.core.Board
import calepin.core.Destination
import calepin.core.Item
import calepin.core.ItemKind
import calepin.core.ListDirection
import calepin.core.Note
import calepin.core.Notebook
import calepin.core.PageVersion
import calepin.core.Polyline
import calepin.core.Row
import calepin.core.StorageException
import calepin.core.SyncException
import java.io.File
import java.io.FileNotFoundException
import java.io.IOException
import java.io.OutputStream
import java.util.zip.ZipEntry
import java.util.zip.ZipOutputStream
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.MainScope
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext

sealed interface PagePreview {
    class Line(val text: String) : PagePreview

    class Picture(val lines: List<Polyline>) : PagePreview

    companion object {
        val PICTURE_SIZE = DpSize(72.dp, 44.dp)
    }
}

sealed interface OpenedPage {
    val id: String

    class OfNote(override val id: String, val name: String, val note: Note) : OpenedPage

    class OfWhiteboard(override val id: String, val board: BoardState) : OpenedPage
}

class PageHistory(val page: Item, val versions: List<PageVersion>) {
    var shownVersion by mutableStateOf<PageVersion?>(null)
}

class NotebookState(val notebook: Notebook) {
    var rows by mutableStateOf(emptyList<Row>())
        private set
    var recentlyDeletedRows by mutableStateOf(emptyList<Row>())
        private set
    var openedPage by mutableStateOf<OpenedPage?>(null)
        private set
    var failure by mutableStateOf<Exception?>(null)
        private set
    var history by mutableStateOf<PageHistory?>(null)
        private set
    var recoveryKey by mutableStateOf<String?>(null)
        private set
    val receivedChanges = MutableSharedFlow<Unit>()
    val listPosition = LazyListState()
    val previews = mutableStateMapOf<String, PagePreview>()
    private val scope = MainScope()
    private val expandedFolderIds = mutableSetOf<String>()
    private var refreshPreviewOnClose: () -> Unit = {}

    init {
        refreshRows()
        recoveryKey = notebook.recoveryKey()
    }

    fun startSync() = linkInBackground { notebook.startSync() }

    fun joinSync(typedKey: String) = linkInBackground { notebook.joinSync(typedKey) }

    fun syncInBackground() {
        scope.launch { sync() }
    }

    fun showHistory(page: Item) = reportFailure {
        history = PageHistory(page, notebook.versionsNewestFirst(page.id))
    }

    fun closeHistory() {
        history = null
    }

    fun pastPage(page: Item, version: PageVersion): OpenedPage? {
        var past: OpenedPage? = null
        reportFailure {
            past = when (page.kind) {
                ItemKind.FOLDER -> null
                ItemKind.NOTE -> opened(page, notebook.openPastNote(page.id, version))
                ItemKind.WHITEBOARD -> opened(page, notebook.openPastWhiteboard(page.id, version))
            }
        }
        return past
    }

    fun restore(page: Item, version: PageVersion) = reportFailure {
        notebook.restoreVersion(page.id, version)
        history = null
        open(page)
    }

    private fun linkInBackground(link: () -> Unit) {
        scope.launch {
            try {
                withContext(Dispatchers.IO) { link() }
                recoveryKey = notebook.recoveryKey()
            } catch (caught: SyncException) {
                failure = caught
            }
        }
    }

    fun export(openZip: () -> OutputStream?, showDone: () -> Unit) = writeInBackground(
        write = {
            val files = notebook.exportedFiles()
            ZipOutputStream(openZip() ?: throw FileNotFoundException()).use { zip ->
                for (file in files) {
                    zip.putNextEntry(ZipEntry(file.path))
                    zip.write(file.contents.toByteArray())
                }
            }
        },
        use = { showDone() },
    )

    fun share(page: Item, folder: File, send: (List<File>) -> Unit) = writeInBackground(
        write = {
            folder.deleteRecursively()
            folder.mkdirs()
            notebook.sharedFiles(page.id).map { file ->
                File(folder, file.path).apply { writeText(file.contents) }
            }
        },
        use = send,
    )

    private fun <Written> writeInBackground(write: () -> Written, use: (Written) -> Unit) {
        scope.launch {
            try {
                use(withContext(Dispatchers.IO) { write() })
            } catch (caught: StorageException) {
                failure = caught
            } catch (caught: IOException) {
                failure = caught
            }
        }
    }

    suspend fun sync(): Boolean {
        try {
            val changedPageIds = withContext(Dispatchers.IO) { notebook.sync() }
            if (changedPageIds.isNotEmpty()) showReceivedChanges(changedPageIds)
        } catch (_: SyncException.Connection) {
            return true
        } catch (caught: SyncException) {
            failure = caught
            return false
        }
        return true
    }

    private suspend fun showReceivedChanges(changedPageIds: List<String>) {
        changeList { previews -= changedPageIds.toSet() }
        val page = openedPage
        if (page != null && notebook.item(page.id) == null) openedPage = null
        if (page is OpenedPage.OfWhiteboard) page.board.showReceivedChanges()
        receivedChanges.emit(Unit)
    }

    fun refreshedText(note: Note): String? {
        var text: String? = null
        reportFailure { text = note.refresh() }
        return text
    }

    fun newSearch(): SearchState? {
        var created: SearchState? = null
        reportFailure { created = SearchState(notebook.search(), ::picture) }
        return created
    }

    fun activate(item: Item) = reportFailure {
        if (item.kind == ItemKind.FOLDER) {
            if (!expandedFolderIds.remove(item.id)) expandedFolderIds.add(item.id)
            refreshRows()
        } else {
            open(item)
        }
    }

    fun openInk(note: Note) = BoardState(note.openInk(), ::reportFailure)

    fun openLinkedPage(id: String) = reportFailure {
        refreshPreviewOnClose()
        notebook.item(id)?.let(::open)
    }

    fun close() {
        refreshPreviewOnClose()
        openedPage = null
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

    fun report(caught: Exception) {
        failure = caught
    }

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
        refreshPreviewOnClose = { previews[item.id] = preview(opened) }
    }

    private fun opened(item: Item): OpenedPage? = when (item.kind) {
        ItemKind.FOLDER -> null
        ItemKind.NOTE -> opened(item, notebook.openNote(item.id))
        ItemKind.WHITEBOARD -> opened(item, notebook.openWhiteboard(item.id))
    }

    private fun opened(item: Item, note: Note) = OpenedPage.OfNote(item.id, item.name, note)

    private fun opened(item: Item, board: Board) =
        OpenedPage.OfWhiteboard(item.id, BoardState(board, ::reportFailure))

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
