import AppKit
import CalepinCore
import Observation
import SwiftUI

enum OpenedPage {
  case note(Note, ink: BoardView)
  case whiteboard(BoardView)

  var id: ObjectIdentifier {
    switch self {
    case .note(let note, _): ObjectIdentifier(note)
    case .whiteboard(let boardView): ObjectIdentifier(boardView)
    }
  }
}

struct ShownHistory {
  let page: Item
  let versions: [PageVersion]
  var version: PageVersion
  var openedPage: OpenedPage
}

enum PagePreview {
  static let pictureSize = CGSize(width: 38, height: 24)

  case line(String)
  case picture([Polyline])
}

enum Naming {
  case create(ItemKind, inFolder: String?)
  case rename(Item)

  var title: String {
    switch self {
    case .create(.note, _): "New note"
    case .create(.whiteboard, _): "New whiteboard"
    case .create(.folder, _): "New folder"
    case .rename(let item): "Rename “\(item.name)”"
    }
  }
}

@MainActor
@Observable
final class NotebookState {
  var tool = Tool.pen
  var naming: Naming? {
    didSet {
      switch naming {
      case .create: typedName = ""
      case .rename(let item): typedName = item.name
      case nil: break
      }
    }
  }
  var typedName = ""
  var askedDeletion: Row?
  var showsRecentlyDeleted = false
  var hoveredFolderId: String?
  private(set) var rows: [Row] = []
  private(set) var recentlyDeletedRows: [Row] = []
  private(set) var selectedPage: Item?
  private(set) var previews: [String: PagePreview] = [:]
  private(set) var openedPage: OpenedPage?
  var search: SearchState?
  var isSyncShown = false
  private(set) var history: ShownHistory?
  private(set) var recoveryKey: String?
  private(set) var isStartingSync = false
  @ObservationIgnored var showReceivedNote: () -> Void = {}
  var isPenOn = false {
    didSet {
      if case .note(_, let ink) = openedPage {
        ink.isDrawable = isPenOn
        ink.window?.makeFirstResponder(isPenOn ? nil : ink.superview)
      }
    }
  }

  var isPanelShown: Bool {
    naming != nil || askedDeletion != nil || isSyncShown || search != nil
  }

  let notebook: Notebook
  private var expandedFolderIds: Set<String> = []
  private var draggedItem: Item?

  init(folder: URL) throws {
    notebook = try Notebook.open(folder: folder.path)
    try refreshRows()
    recoveryKey = try notebook.recoveryKey()
    keepSyncing()
  }

  func startSync(typedKey: String) {
    isStartingSync = true
    Task {
      do {
        try await inBackground { notebook in
          if typedKey.isEmpty {
            try notebook.startSync()
          } else {
            try notebook.joinSync(recoveryKey: typedKey)
          }
        }
        recoveryKey = try notebook.recoveryKey()
        keepSyncing()
      } catch {
        NSAlert(error: error).runModal()
      }
      isStartingSync = false
    }
  }

  func askWhereToExport() {
    let today = Date.now.formatted(.iso8601.year().month().day())
    let panel = NSSavePanel()
    panel.nameFieldStringValue = "Calepin \(today)"
    panel.prompt = "Export"
    if panel.runModal() == .OK, let folder = panel.url {
      Task { await export(to: folder) }
    }
  }

  func export(to folder: URL) async {
    do {
      try await inBackground { notebook in
        let files = try notebook.exportedFiles()
        if FileManager.default.fileExists(atPath: folder.path) {
          try FileManager.default.trashItem(at: folder, resultingItemURL: nil)
        }
        _ = try write(files, into: folder)
      }
      NSWorkspace.shared.activateFileViewerSelecting([folder])
    } catch {
      NSAlert(error: error).runModal()
    }
  }

  func share(_ page: Item) {
    alertOnFailure {
      let folder = FileManager.default.temporaryDirectory.appending(path: UUID().uuidString)
      let files = try write(notebook.sharedFiles(pageId: page.id), into: folder)
      if let window = NSApp.windows.first(where: \.canBecomeMain), let view = window.contentView {
        let mouse = view.convert(window.mouseLocationOutsideOfEventStream, from: nil)
        let anchor = CGRect(
          x: min(max(mouse.x, 0), view.bounds.maxX - 1),
          y: min(max(mouse.y, 0), view.bounds.maxY - 1), width: 1, height: 1)
        NSSharingServicePicker(items: files).show(
          relativeTo: anchor, of: view, preferredEdge: .maxX)
      }
    }
  }

  private func keepSyncing() {
    guard recoveryKey != nil else { return }
    Task {
      while true {
        do {
          let changedPageIds = try await inBackground { try $0.sync() }
          if !changedPageIds.isEmpty {
            try showReceivedChanges(changedPageIds)
          }
        } catch SyncError.Connection {
        } catch {
          NSAlert(error: error).runModal()
          return
        }
        try await Task.sleep(for: .seconds(3))
      }
    }
  }

  private func inBackground<Value: Sendable>(
    _ work: @escaping @Sendable (Notebook) throws -> Value
  ) async throws -> Value {
    let notebook = notebook
    return try await Task.detached { try work(notebook) }.value
  }

  private func showReceivedChanges(_ changedPageIds: [String]) throws {
    for id in changedPageIds {
      previews[id] = nil
    }
    try refreshRows()
    switch openedPage {
    case _ where selectedPage == nil: try select(nil)
    case .note: showReceivedNote()
    case .whiteboard(let boardView): boardView.showReceivedChanges()
    case nil: break
    }
  }

  func showHistory(of page: Item) {
    alertOnFailure {
      let versions = try notebook.versionsNewestFirst(id: page.id)
      if let newest = versions.first, let opened = try open(page, at: newest) {
        try select(nil)
        history = ShownHistory(
          page: page, versions: versions, version: newest, openedPage: opened)
      }
    }
  }

  func showVersion(_ version: PageVersion) {
    alertOnFailure {
      if let history, let opened = try open(history.page, at: version) {
        self.history?.version = version
        self.history?.openedPage = opened
      }
    }
  }

  func restoreShownVersion() {
    alertOnFailure {
      if let history {
        try notebook.restoreVersion(id: history.page.id, version: history.version)
        try select(history.page)
      }
    }
  }

  func closeHistory() {
    alertOnFailure { try select(history?.page) }
  }

  private func open(_ page: Item, at version: PageVersion) throws -> OpenedPage? {
    switch page.kind {
    case .folder: nil
    case .note: try opened(notebook.openPastNote(id: page.id, version: version))
    case .whiteboard:
      .whiteboard(
        readOnly(BoardView(board: try notebook.openPastWhiteboard(id: page.id, version: version))))
    }
  }

  private func opened(_ note: Note) throws -> OpenedPage {
    .note(note, ink: readOnly(BoardView(board: try note.openInk(), isOverText: true)))
  }

  private func readOnly(_ boardView: BoardView) -> BoardView {
    boardView.isDrawable = false
    return boardView
  }

  func startSearch() {
    alertOnFailure { search = try newSearch() }
  }

  func newSearch() throws -> SearchState {
    SearchState(search: try notebook.search()) { [weak self] page in
      guard let self else { return nil }
      return try? open(page).map(preview)
    }
  }

  func openLinkedPage(id: String) {
    alertOnFailure {
      if let page = try notebook.item(id: id) {
        try select(page)
      }
    }
  }

  func activate(_ item: Item) {
    alertOnFailure {
      if item.kind == .folder {
        expandedFolderIds.formSymmetricDifference([item.id])
        try refreshRows()
      } else {
        try select(item)
      }
    }
  }

  func selectNeighbour(_ direction: MoveCommandDirection) {
    let shown = rows + (showsRecentlyDeleted ? recentlyDeletedRows : [])
    let pages = shown.map(\.item).filter { $0.kind != .folder }
    guard let index = pages.firstIndex(where: { $0.id == selectedPage?.id }) else { return }
    let neighbour = direction == .up ? index - 1 : index + 1
    if direction == .up || direction == .down, pages.indices.contains(neighbour) {
      alertOnFailure { try select(pages[neighbour]) }
    }
  }

  func refreshOpenedPreview() {
    if let selectedPage, let openedPage {
      previews[selectedPage.id] = preview(openedPage)
    }
  }

  func save(_ naming: Naming, name: String) {
    guard self.naming != nil else { return }
    self.naming = nil
    alertOnFailure {
      switch naming {
      case .create(let kind, let folderId):
        let item = try notebook.createItem(kind: kind, name: name, folderId: folderId)
        if let folderId {
          expandedFolderIds.insert(folderId)
        }
        if kind != .folder {
          try select(item)
        }
      case .rename(let item):
        try notebook.renameItem(id: item.id, name: name)
        previews.removeAll()
        if case .note = openedPage {
          try select(selectedPage)
        }
      }
      try refreshRows()
    }
  }

  func destinations(for item: Item) -> [Destination] {
    (try? notebook.destinations(id: item.id)) ?? []
  }

  func move(_ item: Item, to destination: Destination) {
    alertOnFailure {
      try notebook.moveItem(id: item.id, destination: destination)
      try refreshRows()
    }
  }

  func startDragging(_ item: Item) -> NSItemProvider {
    draggedItem = item
    let provider = NSItemProvider()
    provider.registerDataRepresentation(for: .calepinItem, visibility: .ownProcess) { finish in
      finish(Data(item.id.utf8), nil)
      return nil
    }
    return provider
  }

  func dropDestination(inFolder folderId: String?) -> Destination? {
    draggedItem.flatMap { item in
      destinations(for: item).first { $0.folderId == folderId }
    }
  }

  func dropDraggedItem(inFolder folderId: String?) -> Bool {
    hoveredFolderId = nil
    guard let draggedItem, let destination = dropDestination(inFolder: folderId) else {
      return false
    }
    move(draggedItem, to: destination)
    return true
  }

  func restore(_ item: Item) {
    alertOnFailure {
      try notebook.restore(id: item.id)
      try refreshRows()
    }
  }

  func askToDelete(_ row: Row) {
    if row.deletionQuestion == nil {
      delete(row.item)
    } else {
      askedDeletion = row
    }
  }

  func delete(_ item: Item) {
    askedDeletion = nil
    alertOnFailure {
      if item.isDeleted {
        try notebook.deleteForever(id: item.id)
      } else {
        try notebook.moveToRecentlyDeleted(id: item.id)
      }
      try refreshRows()
      if selectedPage?.isDeleted != false {
        try select(nil)
      }
    }
  }

  func deleteSelectedPage() {
    let shown = rows + recentlyDeletedRows
    if let row = shown.first(where: { $0.item.id == selectedPage?.id }) {
      askToDelete(row)
    }
  }

  func undo() {
    if let activeBoard {
      activeBoard.undo()
    } else {
      NSApp.sendAction(Selector(("undo:")), to: nil, from: nil)
    }
  }

  func redo() {
    if let activeBoard {
      activeBoard.redo()
    } else {
      NSApp.sendAction(Selector(("redo:")), to: nil, from: nil)
    }
  }

  private var activeBoard: BoardView? {
    switch openedPage {
    case .whiteboard(let boardView): boardView
    case .note(_, let ink): isPenOn ? ink : nil
    case nil: nil
    }
  }

  private func select(_ page: Item?) throws {
    isPenOn = false
    history = nil
    selectedPage = page
    openedPage = nil
    openedPage = try page.flatMap(open)
    refreshOpenedPreview()
  }

  private func refreshRows() throws {
    let lists = try notebook.rowLists(
      expandedFolderIds: Array(expandedFolderIds), direction: .topDown)
    rows = lists.main
    recentlyDeletedRows = lists.recentlyDeleted
    selectedPage = try selectedPage.flatMap { try notebook.item(id: $0.id) }
    for item in (rows + recentlyDeletedRows).map(\.item) where previews[item.id] == nil {
      previews[item.id] = try open(item).map(preview)
    }
  }

  private func open(_ item: Item) throws -> OpenedPage? {
    switch item.kind {
    case .folder:
      return nil
    case .note:
      return try opened(notebook.openNote(id: item.id))
    case .whiteboard:
      let boardView = BoardView(board: try notebook.openWhiteboard(id: item.id))
      boardView.onChange = { [weak self] in self?.refreshOpenedPreview() }
      return .whiteboard(boardView)
    }
  }

  private func preview(_ page: OpenedPage) -> PagePreview {
    switch page {
    case .note(let note, _): .line(note.firstLine())
    case .whiteboard(let boardView): .picture(boardView.picture(size: PagePreview.pictureSize))
    }
  }
}

private func write(_ files: [ExportedFile], into folder: URL) throws -> [URL] {
  try FileManager.default.createDirectory(at: folder, withIntermediateDirectories: true)
  return try files.map { file in
    let url = folder.appending(path: file.path)
    try FileManager.default.createDirectory(
      at: url.deletingLastPathComponent(), withIntermediateDirectories: true)
    try Data(file.contents.utf8).write(to: url)
    return url
  }
}
