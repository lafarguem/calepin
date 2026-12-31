import CalepinCore
import Observation
import SwiftUI

struct FoundPage: Identifiable {
  let page: Item
  let preview: PagePreview?

  var id: String { page.id }
}

@MainActor
@Observable
final class SearchState {
  var query = "" {
    didSet { find() }
  }
  private(set) var found: [FoundPage] = []
  private(set) var selectedIndex = 0

  private let search: Search
  private let picture: (Item) -> PagePreview?
  private var pictures: [String: PagePreview?] = [:]

  init(search: Search, picture: @escaping (Item) -> PagePreview?) {
    self.search = search
    self.picture = picture
    find()
  }

  var selectedPage: Item? {
    found.indices.contains(selectedIndex) ? found[selectedIndex].page : nil
  }

  func moveSelection(by offset: Int) {
    selectedIndex = min(max(selectedIndex + offset, 0), max(found.count - 1, 0))
  }

  private func find() {
    selectedIndex = 0
    found = search.results(query: query).map { result in
      let isNote = result.page.kind == .note
      return FoundPage(
        page: result.page, preview: isNote ? .line(result.line) : cachedPicture(result.page))
    }
  }

  private func cachedPicture(_ page: Item) -> PagePreview? {
    if let known = pictures[page.id] {
      return known
    }
    let drawn = picture(page)
    pictures[page.id] = drawn
    return drawn
  }
}

struct SearchPanel: View {
  @Bindable var search: SearchState
  let close: (Item?) -> Void
  @FocusState private var isQueryFocused: Bool

  var body: some View {
    ZStack(alignment: .top) {
      Color.black.opacity(0.001)
        .onTapGesture { close(nil) }
      VStack(spacing: 0) {
        TextField("Search", text: $search.query)
          .textFieldStyle(.plain)
          .font(.instrumentSans(size: 16))
          .foregroundStyle(Color(nsColor: .ink))
          .focused($isQueryFocused)
          .padding(EdgeInsets(top: 16, leading: 20, bottom: 16, trailing: 20))
          .onSubmit { search.selectedPage.map(close) }
          .onKeyPress(.upArrow) { move(-1) }
          .onKeyPress(.downArrow) { move(1) }
          .onExitCommand { close(nil) }
        if search.found.isEmpty {
          Text("Nothing found")
            .font(.instrumentSans(size: 14))
            .foregroundStyle(Color(nsColor: .faint))
            .padding(.bottom, 20)
        } else {
          FoundPages(search: search, maxHeight: 320, choose: close)
        }
      }
      .frame(width: 480)
      .floating(in: RoundedRectangle(cornerRadius: 14))
      .padding(.top, 80)
    }
    .onAppear { isQueryFocused = true }
  }

  private func move(_ offset: Int) -> KeyPress.Result {
    search.moveSelection(by: offset)
    return .handled
  }
}

struct FoundPages: View {
  let search: SearchState
  let maxHeight: CGFloat
  let choose: (Item) -> Void

  var body: some View {
    ScrollViewReader { scroll in
      ScrollView {
        LazyVStack(spacing: 2) {
          ForEach(Array(search.found.enumerated()), id: \.element.id) { index, found in
            Button {
              choose(found.page)
            } label: {
              ItemLabel(name: found.page.name, preview: found.preview)
                .background(
                  Color(nsColor: index == search.selectedIndex ? .selected : .clear),
                  in: RoundedRectangle(cornerRadius: 7))
            }
            .buttonStyle(.plain)
          }
        }
        .padding(EdgeInsets(top: 0, leading: 10, bottom: 10, trailing: 10))
      }
      .frame(maxHeight: maxHeight)
      .fixedSize(horizontal: false, vertical: true)
      .onChange(of: search.selectedIndex) { scroll.scrollTo(search.selectedPage?.id) }
    }
  }
}
