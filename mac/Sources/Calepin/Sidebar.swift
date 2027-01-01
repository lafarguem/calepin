import CalepinCore
import SwiftUI

struct Sidebar: View {
  static let width: CGFloat = 236

  let state: NotebookState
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
        .animation(.gentle, value: state.rows + state.recentlyDeletedRows)
        .animation(.gentle, value: state.showsRecentlyDeleted)
      }
      .onDrop(of: [.calepinItem], delegate: RowDrop(state: state, folderId: nil))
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
    .frame(width: Self.width)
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
    ForEach(rows, id: \.item.id) { row in
      if row.item.isDeleted {
        self.row(row)
      } else {
        self.row(row)
          .onDrag {
            state.startDragging(row.item)
          } preview: {
            label(row)
              .frame(width: 216)
              .background(Color(nsColor: .page), in: RoundedRectangle(cornerRadius: 7))
              .overlay(RoundedRectangle(cornerRadius: 7).strokeBorder(Color(nsColor: .line)))
          }
          .onDrop(
            of: [.calepinItem], delegate: RowDrop(state: state, folderId: row.dropFolderId))
      }
    }
  }

  private func row(_ row: Row) -> some View {
    let isHighlighted =
      row.item.id == state.selectedPage?.id || row.item.id == state.hoveredFolderId
    return label(row)
      .highlighted(isHighlighted)
      .onTapGesture {
        state.activate(row.item)
        isListFocused = true
      }
      .accessibilityElement(children: .combine)
      .accessibilityAddTraits(.isButton)
      .padding(.leading, 10 + 14 * CGFloat(row.depth))
      .padding(.trailing, 10)
      .contextMenu { ItemMenu(state: state, row: row) }
  }

  private func label(_ row: Row) -> ItemLabel {
    ItemLabel(
      name: row.item.name, pageCount: row.pageCount, preview: state.previews[row.item.id])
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
      if item.kind != .folder {
        Button("History…") { state.showHistory(of: item) }
        Button("Share…") { state.share(item) }
      }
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
