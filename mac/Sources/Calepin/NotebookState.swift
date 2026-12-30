import AppKit
import CalepinCore
import Observation

enum OpenedPage {
  case note(Note)
  case whiteboard(BoardView)
}

@MainActor
@Observable
final class NotebookState {
  var tool = Tool.pen
  var selectedId: String? {
    didSet { alertOnFailure(openSelectedPage) }
  }
  private(set) var pages: [Page]
  private(set) var openedPage: OpenedPage?

  private let notebook: Notebook

  init(folder: URL) throws {
    notebook = try Notebook.open(folder: folder.path)
    pages = try notebook.pagesNewestFirst()
  }

  func create(kind: PageKind, name: String) {
    alertOnFailure {
      let page = try notebook.createPage(kind: kind, name: name)
      pages = try notebook.pagesNewestFirst()
      selectedId = page.id
    }
  }

  func rename(_ page: Page, to name: String) {
    alertOnFailure {
      try notebook.renamePage(id: page.id, name: name)
      pages = try notebook.pagesNewestFirst()
    }
  }

  func undo() {
    if case .whiteboard(let boardView) = openedPage {
      boardView.undo()
    } else {
      NSApp.sendAction(Selector(("undo:")), to: nil, from: nil)
    }
  }

  func redo() {
    if case .whiteboard(let boardView) = openedPage {
      boardView.redo()
    } else {
      NSApp.sendAction(Selector(("redo:")), to: nil, from: nil)
    }
  }

  private func openSelectedPage() throws {
    openedPage = nil
    guard let page = pages.first(where: { $0.id == selectedId }) else { return }
    switch page.kind {
    case .note:
      openedPage = .note(try notebook.openNote(id: page.id))
    case .whiteboard:
      openedPage = .whiteboard(BoardView(board: try notebook.openWhiteboard(id: page.id)))
    }
  }
}
