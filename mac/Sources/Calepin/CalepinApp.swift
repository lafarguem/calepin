import CalepinCore
import SwiftUI

@main
struct CalepinApp: App {
  @State private var tool = Tool.pen
  @State private var boardView = BoardView()

  var body: some Scene {
    Window("Calepin", id: "board") {
      BoardCanvas(boardView: boardView, tool: tool)
        .toolbar {
          Picker("Tool", selection: $tool) {
            Text("Pen").tag(Tool.pen)
            Text("Eraser").tag(Tool.eraser)
          }
          .pickerStyle(.segmented)
        }
    }
    .commands {
      CommandGroup(replacing: .undoRedo) {
        Button("Undo", action: boardView.undo)
          .keyboardShortcut("z")
        Button("Redo", action: boardView.redo)
          .keyboardShortcut("z", modifiers: [.command, .shift])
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
