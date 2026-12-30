package calepin.app

import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.setValue
import calepin.core.Note
import calepin.core.Notebook
import calepin.core.Page
import calepin.core.PageKind
import calepin.core.StorageException

sealed interface OpenedPage {
    class OfNote(val note: Note) : OpenedPage

    class OfWhiteboard(val board: BoardState) : OpenedPage
}

class NotebookState(private val notebook: Notebook) {
    var pages by mutableStateOf(notebook.pagesNewestFirst())
        private set
    var openedPage by mutableStateOf<OpenedPage?>(null)
        private set
    var failure by mutableStateOf<StorageException?>(null)
        private set

    fun open(page: Page) = reportFailure {
        openedPage = when (page.kind) {
            PageKind.NOTE -> OpenedPage.OfNote(notebook.openNote(page.id))
            PageKind.WHITEBOARD ->
                OpenedPage.OfWhiteboard(
                    BoardState(notebook.openWhiteboard(page.id), ::reportFailure),
                )
        }
    }

    fun close() {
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

    private fun reportFailure(change: () -> Unit) {
        try {
            change()
        } catch (caught: StorageException) {
            failure = caught
        }
    }
}
