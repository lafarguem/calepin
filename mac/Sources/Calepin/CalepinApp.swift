import SwiftUI

@main
struct CalepinApp: App {
  @State private var notebook = Result {
    try NotebookState(folder: .applicationSupportDirectory.appending(path: "Calepin"))
  }

  var body: some Scene {
    Window("Calepin", id: "notebook") {
      switch notebook {
      case .success(let state):
        NotebookView(state: state)
      case .failure(let error):
        Text(error.localizedDescription).padding()
      }
    }
    .windowStyle(.hiddenTitleBar)
    .defaultSize(width: 900, height: 580)
    .commands {
      if case .success(let state) = notebook {
        CommandGroup(replacing: .newItem) {
          Button("New Note…") { state.naming = .create(.note, inFolder: nil) }
            .keyboardShortcut("n")
          Button("New Whiteboard…") { state.naming = .create(.whiteboard, inFolder: nil) }
            .keyboardShortcut("n", modifiers: [.command, .shift])
          Button("New Folder…") { state.naming = .create(.folder, inFolder: nil) }
            .keyboardShortcut("n", modifiers: [.command, .option])
          Divider()
          Button("Page History…") { state.selectedPage.map(state.showHistory) }
            .disabled(state.selectedPage == nil)
          Button("Share Page…") { state.selectedPage.map(state.share) }
            .disabled(state.selectedPage == nil)
          Button("Sync with Another Device…") { state.isSyncShown = true }
          Button("Export as Markdown…", action: state.askWhereToExport)
        }
        CommandGroup(after: .textEditing) {
          Button("Search…", action: state.startSearch)
            .keyboardShortcut("k")
        }
        CommandGroup(replacing: .undoRedo) {
          Button("Undo", action: state.undo)
            .keyboardShortcut("z")
          Button("Redo", action: state.redo)
            .keyboardShortcut("z", modifiers: [.command, .shift])
        }
      }
    }
  }
}
