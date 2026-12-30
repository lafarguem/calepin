import CalepinCore
import SwiftUI

private enum Naming {
  case create(PageKind)
  case rename(Page)

  var title: String {
    switch self {
    case .create(.note): "New note"
    case .create(.whiteboard): "New whiteboard"
    case .rename(let page): "Rename “\(page.name)”"
    }
  }
}

struct NotebookView: View {
  @Bindable var state: NotebookState
  @State private var naming: Naming?
  @State private var name = ""

  var body: some View {
    NavigationSplitView {
      List(state.pages, id: \.id, selection: $state.selectedId) { page in
        Label(page.name, systemImage: page.kind == .note ? "doc.text" : "scribble")
          .contextMenu {
            Button("Rename…") { ask(.rename(page), suggestion: page.name) }
          }
      }
      .toolbar {
        Button("New note", systemImage: "square.and.pencil") {
          ask(.create(.note), suggestion: "")
        }
        .keyboardShortcut("n")
        Button("New whiteboard", systemImage: "scribble.variable") {
          ask(.create(.whiteboard), suggestion: "")
        }
      }
      .navigationSplitViewColumnWidth(min: 220, ideal: 240)
    } detail: {
      openedPage
        .id(state.selectedId)
        .navigationTitle(state.pages.first { $0.id == state.selectedId }?.name ?? "Calepin")
    }
    .alert(naming?.title ?? "", isPresented: isNaming, presenting: naming) { naming in
      TextField("Name", text: $name)
      Button("Save") { save(naming) }
        .disabled(name.isEmpty)
      Button("Cancel", role: .cancel) {}
    }
  }

  @ViewBuilder
  private var openedPage: some View {
    switch state.openedPage {
    case .note(let note):
      NoteEditor(note: note)
    case .whiteboard(let boardView):
      BoardCanvas(boardView: boardView, tool: state.tool)
        .toolbar {
          Picker("Tool", selection: $state.tool) {
            Text("Pen").tag(Tool.pen)
            Text("Eraser").tag(Tool.eraser)
          }
          .pickerStyle(.segmented)
        }
    case nil:
      Text("Choose or create a page")
        .foregroundStyle(.secondary)
    }
  }

  private var isNaming: Binding<Bool> {
    Binding(get: { naming != nil }, set: { if !$0 { naming = nil } })
  }

  private func ask(_ naming: Naming, suggestion: String) {
    name = suggestion
    self.naming = naming
  }

  private func save(_ naming: Naming) {
    switch naming {
    case .create(let kind): state.create(kind: kind, name: name)
    case .rename(let page): state.rename(page, to: name)
    }
  }
}

private struct NoteEditor: View {
  let note: Note
  @State private var text: String

  init(note: Note) {
    self.note = note
    _text = State(initialValue: note.text())
  }

  var body: some View {
    TextEditor(text: $text)
      .font(.system(size: 15))
      .padding(12)
      .background(Color(nsColor: .textBackgroundColor))
      .onChange(of: text) {
        alertOnFailure { try note.setText(newText: text) }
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
