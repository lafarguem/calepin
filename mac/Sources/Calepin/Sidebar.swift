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

struct Sidebar: View {
  let state: NotebookState
  @State private var naming: Naming?
  @State private var name = ""
  @FocusState private var isListFocused: Bool

  var body: some View {
    VStack(spacing: 0) {
      ScrollView {
        LazyVStack(spacing: 2) {
          ForEach(state.pages, id: \.id) { page in
            row(page)
          }
        }
      }
      .focusable()
      .focusEffectDisabled()
      .focused($isListFocused)
      .onMoveCommand(perform: state.selectNeighbour)
      HStack {
        Spacer()
        createButton("Note", kind: .note)
          .keyboardShortcut("n")
        Spacer()
        createButton("Whiteboard", kind: .whiteboard)
        Spacer()
      }
      .padding(EdgeInsets(top: 14, leading: 16, bottom: 14, trailing: 16))
    }
    .padding(.top, 48)
    .frame(width: 236)
    .background(Color(nsColor: .side))
    .alert(naming?.title ?? "", isPresented: isNaming, presenting: naming) { naming in
      TextField("Name", text: $name)
      Button("Save") { save(naming) }
        .disabled(name.isEmpty)
      Button("Cancel", role: .cancel) {}
    }
  }

  private func row(_ page: Page) -> some View {
    Button {
      state.selectedId = page.id
      isListFocused = true
    } label: {
      PageRow(page: page, preview: state.previews[page.id])
        .background(
          Color(nsColor: page.id == state.selectedId ? .selected : .clear),
          in: RoundedRectangle(cornerRadius: 7)
        )
        .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .padding(.horizontal, 10)
    .contextMenu {
      Button("Rename…") { ask(.rename(page), suggestion: page.name) }
    }
  }

  private func createButton(_ title: String, kind: PageKind) -> some View {
    Button {
      ask(.create(kind), suggestion: "")
    } label: {
      HStack(spacing: 8) {
        IconView(icon: .plus, size: 20)
        Text(title).font(.instrumentSans(size: 13, weight: .semibold))
      }
      .foregroundStyle(Color(nsColor: .ink))
      .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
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

private struct PageRow: View {
  let page: Page
  let preview: PagePreview?

  var body: some View {
    HStack(spacing: 12) {
      VStack(alignment: .leading, spacing: 0) {
        Text(page.name)
          .font(.instrumentSans(size: 14, weight: .medium))
          .foregroundStyle(Color(nsColor: .ink))
        if case .firstLine(let line) = preview, !line.isEmpty {
          Text(line)
            .font(.instrumentSans(size: 12))
            .foregroundStyle(Color(nsColor: .faint))
        }
      }
      .lineLimit(1)
      Spacer(minLength: 0)
      if case .picture(let lines) = preview {
        LineDrawing(lines: lines, lineWidth: 1)
          .foregroundStyle(Color(nsColor: .ink))
          .frame(width: PagePreview.pictureSize.width, height: PagePreview.pictureSize.height)
          .padding(4)
          .background(Color(nsColor: .page), in: RoundedRectangle(cornerRadius: 6))
          .overlay(
            RoundedRectangle(cornerRadius: 6).strokeBorder(Color(nsColor: .line)))
      }
    }
    .padding(EdgeInsets(top: 6, leading: 10, bottom: 6, trailing: 10))
    .frame(minHeight: 44)
  }
}
