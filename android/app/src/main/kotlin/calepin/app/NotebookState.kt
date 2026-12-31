package calepin.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateMapOf
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import androidx.compose.ui.unit.DpSize
import androidx.compose.ui.unit.dp
import calepin.core.Note
import calepin.core.Notebook
import calepin.core.Page
import calepin.core.PageKind
import calepin.core.Polyline
import calepin.core.StorageException

sealed interface PagePreview {
    class FirstLine(val text: String) : PagePreview

    class Picture(val lines: List<Polyline>) : PagePreview

    companion object {
        val PICTURE_SIZE = DpSize(72.dp, 44.dp)
    }
}

sealed interface OpenedPage {
    class OfNote(val name: String, val note: Note) : OpenedPage

    class OfWhiteboard(val board: BoardState) : OpenedPage
}

class NotebookState(private val notebook: Notebook) {
    var pages by mutableStateOf(notebook.pagesNewestFirst())
        private set
    var openedPage by mutableStateOf<OpenedPage?>(null)
        private set
    private var refreshPreviewOnClose: () -> Unit = {}
    var failure by mutableStateOf<StorageException?>(null)
        private set

    val previews = mutableStateMapOf<String, PagePreview>()

    init {
        pages.forEach { previews[it.id] = preview(opened(it)) }
    }

    fun open(page: Page) = reportFailure {
        val opened = opened(page)
        openedPage = opened
        refreshPreviewOnClose = { previews[page.id] = preview(opened) }
    }

    fun close() {
        refreshPreviewOnClose()
        openedPage = null
    }

    fun create(kind: PageKind, name: String) = reportFailure {
        val page = notebook.createPage(kind, name)
        pages = notebook.pagesNewestFirst()
        open(page)
    }

    fun rename(page: Page, name: String) = reportFailure {
        notebook.renamePage(page.id, name)
        pages = notebook.pagesNewestFirst()
    }

    fun save(note: Note, text: String) = reportFailure { note.setText(text) }

    fun dismissFailure() {
        failure = null
    }

    private fun opened(page: Page): OpenedPage = when (page.kind) {
        PageKind.NOTE -> OpenedPage.OfNote(page.name, notebook.openNote(page.id))
        PageKind.WHITEBOARD ->
            OpenedPage.OfWhiteboard(BoardState(notebook.openWhiteboard(page.id), ::reportFailure))
    }

    private fun preview(page: OpenedPage): PagePreview = when (page) {
        is OpenedPage.OfNote -> PagePreview.FirstLine(page.note.firstLine())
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
