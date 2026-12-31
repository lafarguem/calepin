import AppKit
import CalepinCore
import Observation
import SwiftUI

enum OpenedPage {
  case note(Note)
  case whiteboard(BoardView)
}

enum PagePreview {
  static let pictureSize = CGSize(width: 38, height: 24)

  case firstLine(String)
  case picture([Polyline])
}

@MainActor
@Observable
final class NotebookState {
  var tool = Tool.pen
  var selectedId: String? {
    didSet { alertOnFailure(openSelectedPage) }
  }
  private(set) var pages: [Page]
  private(set) var previews: [String: PagePreview] = [:]
  private(set) var openedPage: OpenedPage?

  private let notebook: Notebook

  init(folder: URL) throws {
    notebook = try Notebook.open(folder: folder.path)
    pages = try notebook.pagesNewestFirst()
    for page in pages {
      previews[page.id] = preview(try open(page))
    }
  }

  var selectedPage: Page? {
    pages.first { $0.id == selectedId }
  }

  func selectNeighbour(_ direction: MoveCommandDirection) {
    guard let index = pages.firstIndex(where: { $0.id == selectedId }) else { return }
    let neighbour = direction == .up ? index - 1 : index + 1
    if direction == .up || direction == .down, pages.indices.contains(neighbour) {
      selectedId = pages[neighbour].id
    }
  }

  func refreshOpenedPreview() {
    if let selectedId, let openedPage {
      previews[selectedId] = preview(openedPage)
    }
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
    openedPage = try selectedPage.map(open)
    refreshOpenedPreview()
  }

  private func open(_ page: Page) throws -> OpenedPage {
    switch page.kind {
    case .note:
      return .note(try notebook.openNote(id: page.id))
    case .whiteboard:
      let boardView = BoardView(board: try notebook.openWhiteboard(id: page.id))
      boardView.onChange = { [weak self] in self?.refreshOpenedPreview() }
      return .whiteboard(boardView)
    }
  }

  private func preview(_ page: OpenedPage) -> PagePreview {
    switch page {
    case .note(let note): .firstLine(note.firstLine())
    case .whiteboard(let boardView): .picture(boardView.picture(size: PagePreview.pictureSize))
    }
  }
}
