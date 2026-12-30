import CalepinCore
import SwiftUI

@main
struct CalepinApp: App {
  @State private var tool = Tool.pen
  @State private var boardView = Result {
    try BoardView(folder: .applicationSupportDirectory.appending(path: "Calepin"))
  }

  var body: some Scene {
    Window("Calepin", id: "board") {
      switch boardView {
      case .success(let boardView):
        BoardCanvas(boardView: boardView, tool: tool)
          .toolbar {
            Picker("Tool", selection: $tool) {
              Text("Pen").tag(Tool.pen)
              Text("Eraser").tag(Tool.eraser)
            }
            .pickerStyle(.segmented)
          }
      case .failure(let error):
        Text(error.localizedDescription).padding()
      }
    }
    .commands {
      CommandGroup(replacing: .undoRedo) {
        if case .success(let boardView) = boardView {
          Button("Undo", action: boardView.undo)
            .keyboardShortcut("z")
          Button("Redo", action: boardView.redo)
            .keyboardShortcut("z", modifiers: [.command, .shift])
        }
      }
    }
  }
}

private struct BoardCanvas: NSViewRepresentable {
  let boardView: BoardView
  let tool: Tool

  func makeNSView(context: Context) -> BoardView {
    boardView
  }

  func updateNSView(_ view: BoardView, context: Context) {
    view.tool = tool
  }
}
