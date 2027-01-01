import CalepinCore
import SwiftUI

struct NotebookView: View {
  static let narrowestPageWidth: CGFloat = 660

  let state: NotebookState

  var body: some View {
    HStack(spacing: 0) {
      ZStack {
        if let history = state.history {
          VersionList(state: state, history: history)
            .transition(.move(edge: .trailing))
        } else {
          Sidebar(state: state)
            .transition(.move(edge: .leading))
        }
      }
      .clipped()
      .animation(.gentle, value: state.history == nil)
      ZStack {
        if let history = state.history {
          PastPage(state: state, history: history)
            .id(history.openedPage.id)
        } else {
          openedPage
            .id(state.openedPage?.id)
        }
      }
      .frame(maxWidth: .infinity, maxHeight: .infinity)
      .background(Color(nsColor: .page))
      .animation(.gentle, value: (state.history?.openedPage ?? state.openedPage)?.id)
    }
    .overlay {
      ZStack { panel }
        .animation(.gentle, value: state.isPanelShown)
    }
    .ignoresSafeArea()
    .frame(minWidth: Sidebar.width + Self.narrowestPageWidth, minHeight: 400)
    .navigationTitle(state.selectedPage?.name ?? "Calepin")
  }

  private var panel: some View {
    Group {
      if let naming = state.naming {
        NameDialog(state: state, naming: naming)
      } else if let row = state.askedDeletion, let question = row.deletionQuestion {
        DeletionDialog(state: state, row: row, question: question)
      } else if state.isSyncShown {
        SyncDialog(state: state)
      } else if let search = state.search {
        SearchPanel(search: search) { page in
          state.search = nil
          if let page {
            state.activate(page)
          }
        }
      }
    }
    .transition(.panel)
  }

  @ViewBuilder
  private var openedPage: some View {
    switch state.openedPage {
    case .note(let note, let ink):
      NotePage(state: state, name: state.selectedPage?.name ?? "", note: note, ink: ink)
        .overlay(alignment: .bottomTrailing) {
          PenBar(state: state)
            .padding(EdgeInsets(top: 0, leading: 0, bottom: 28, trailing: 20))
        }
    case .whiteboard(let boardView):
      BoardCanvas(boardView: boardView, tool: state.tool)
        .overlay(alignment: .bottom) {
          BoardTools(state: state).padding(.bottom, 28)
        }
    case nil:
      Text("Choose or create a page")
        .font(.instrumentSans(size: 16))
        .foregroundStyle(Color(nsColor: .faint))
    }
  }
}

private struct BoardTools: View {
  let state: NotebookState

  var body: some View {
    ToolButtons(state: state)
      .padding(4)
      .floating(in: Capsule())
  }
}

private struct PenBar: View {
  let state: NotebookState

  var body: some View {
    HStack(spacing: 4) {
      if state.isPenOn {
        ToolButtons(state: state)
          .transition(.scale(scale: 0.7, anchor: .trailing).combined(with: .opacity))
      }
      PenSwitch(state: state)
    }
    .padding(4)
    .background {
      Color.clear.floating(in: Capsule()).opacity(state.isPenOn ? 1 : 0)
    }
    .animation(.gentle, value: state.isPenOn)
  }
}

private struct ToolButtons: View {
  @Bindable var state: NotebookState

  var body: some View {
    HStack(spacing: 4) {
      button("Pen", .pen, isActive: state.tool == .pen) { state.tool = .pen }
      button("Eraser", .eraser, isActive: state.tool == .eraser) { state.tool = .eraser }
      button("Select", .select, isActive: state.tool == .select) { state.tool = .select }
      button("Undo", .undo, isActive: false, action: state.undo)
      button("Redo", .redo, isActive: false, action: state.redo)
    }
    .animation(.gentle, value: state.tool)
  }

  private func button(
    _ label: String, _ icon: ControlIcon, isActive: Bool, action: @escaping () -> Void
  ) -> some View {
    Button(action: action) {
      IconView(icon: icon, size: 26)
        .foregroundStyle(Color(nsColor: .ink))
        .frame(width: 64, height: 52)
        .background(Color(nsColor: isActive ? .selected : .clear), in: Capsule())
        .contentShape(Capsule())
    }
    .buttonStyle(.plain)
    .accessibilityLabel(label)
    .help(label)
  }
}

private struct PenSwitch: View {
  let state: NotebookState

  var body: some View {
    Button {
      state.isPenOn.toggle()
    } label: {
      IconView(icon: .sketch, size: 26)
        .foregroundStyle(Color(nsColor: state.isPenOn ? .page : .faint))
        .frame(width: 64, height: 52)
        .background(Color(nsColor: state.isPenOn ? .ink : .clear), in: Capsule())
        .contentShape(Capsule())
    }
    .buttonStyle(.plain)
    .accessibilityLabel(state.isPenOn ? "Stop drawing" : "Draw")
    .help(state.isPenOn ? "Stop drawing" : "Draw")
  }
}

struct BoardCanvas: NSViewRepresentable {
  let boardView: BoardView
  let tool: Tool

  func makeNSView(context: Context) -> BoardView {
    boardView
  }

  func updateNSView(_ view: BoardView, context: Context) {
    view.tool = tool
  }
}
