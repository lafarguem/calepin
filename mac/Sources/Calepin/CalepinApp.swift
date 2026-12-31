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
