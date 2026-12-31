import CalepinCore
import SwiftUI

struct Sidebar: View {
  @Bindable var state: NotebookState
  @FocusState private var isListFocused: Bool

  var body: some View {
    VStack(spacing: 0) {
      ScrollView {
        LazyVStack(spacing: 2) {
          rows(state.rows)
          if !state.recentlyDeletedRows.isEmpty {
            recentlyDeletedHeader
            if state.showsRecentlyDeleted {
              rows(state.recentlyDeletedRows)
            }
          }
        }
      }
      .focusable()
      .focusEffectDisabled()
      .focused($isListFocused)
      .onMoveCommand(perform: state.selectNeighbour)
      .onDeleteCommand(perform: state.deleteSelectedPage)
      HStack {
        Spacer()
        createButton("Note", kind: .note)
        Spacer()
        createButton("Whiteboard", kind: .whiteboard)
        Spacer()
      }
      .padding(EdgeInsets(top: 14, leading: 16, bottom: 14, trailing: 16))
    }
    .padding(.top, 48)
    .frame(width: 236)
    .background(Color(nsColor: .side))
    .overlay(alignment: .topTrailing) {
      Button(action: state.startSearch) {
        IconView(icon: .search, size: 18)
          .foregroundStyle(Color(nsColor: .faint))
          .padding(8)
          .contentShape(Rectangle())
      }
      .buttonStyle(.plain)
      .accessibilityLabel("Search")
      .help("Search (⌘K)")
      .padding(EdgeInsets(top: 6, leading: 0, bottom: 0, trailing: 8))
    }
    .contextMenu {
      Button("New Folder…") { state.naming = .create(.folder, inFolder: nil) }
    }
    .alert(
      state.naming?.title ?? "", isPresented: isPresent($state.naming), presenting: state.naming
    ) { naming in
      TextField("Name", text: $state.typedName)
      Button("Save") { state.save(naming, name: state.typedName) }
        .disabled(state.typedName.isEmpty)
      Button("Cancel", role: .cancel) {}
    }
    .alert(
      state.askedDeletion?.deletionQuestion ?? "", isPresented: isPresent($state.askedDeletion),
      presenting: state.askedDeletion
    ) { row in
      Button("Delete", role: .destructive) { state.delete(row.item) }
      Button("Cancel", role: .cancel) {}
    }
  }

  private var recentlyDeletedHeader: some View {
    Button {
      state.showsRecentlyDeleted.toggle()
    } label: {
      Text("Recently deleted")
        .font(.instrumentSans(size: 12))
        .foregroundStyle(Color(nsColor: .faint))
        .frame(maxWidth: .infinity, minHeight: 44, alignment: .leading)
        .contentShape(Rectangle())
    }
    .buttonStyle(.plain)
    .padding(.horizontal, 20)
  }

  private func rows(_ rows: [Row]) -> some View {
    ForEach(rows, id: \.self) { row in
      Button {
        state.activate(row.item)
        isListFocused = true
      } label: {
        ItemLabel(
          name: row.item.name, pageCount: row.pageCount, preview: state.previews[row.item.id]
        )
        .background(
          Color(nsColor: row.item.id == state.selectedPage?.id ? .selected : .clear),
          in: RoundedRectangle(cornerRadius: 7)
        )
        .contentShape(Rectangle())
      }
      .buttonStyle(.plain)
      .padding(.leading, 10 + 14 * CGFloat(row.depth))
      .padding(.trailing, 10)
      .contextMenu { ItemMenu(state: state, row: row) }
    }
  }

  private func createButton(_ title: String, kind: ItemKind) -> some View {
    Button {
      state.naming = .create(kind, inFolder: nil)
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

  private func isPresent<Value>(_ value: Binding<Value?>) -> Binding<Bool> {
    Binding(get: { value.wrappedValue != nil }, set: { if !$0 { value.wrappedValue = nil } })
  }
}

private struct ItemMenu: View {
  let state: NotebookState
  let row: Row

  var body: some View {
    let item = row.item
    if item.isDeleted {
      Button("Restore") { state.restore(item) }
      Button("Delete Forever…") { state.askToDelete(row) }
    } else {
      if item.kind == .folder {
        Button("New Note…") { state.naming = .create(.note, inFolder: item.id) }
        Button("New Whiteboard…") { state.naming = .create(.whiteboard, inFolder: item.id) }
        Button("New Folder…") { state.naming = .create(.folder, inFolder: item.id) }
        Divider()
      }
      Button("Rename…") { state.naming = .rename(item) }
      let destinations = state.destinations(for: item)
      Menu("Move to") {
        ForEach(destinations, id: \.path) { destination in
          Button(destination.path) { state.move(item, to: destination) }
        }
      }
      .disabled(destinations.isEmpty)
      Divider()
      Button("Delete") { state.askToDelete(row) }
    }
  }
}
