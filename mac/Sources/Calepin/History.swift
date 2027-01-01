import CalepinCore
import SwiftUI

struct VersionList: View {
  let state: NotebookState
  let history: ShownHistory

  var body: some View {
    VStack(spacing: 0) {
      ScrollView {
        LazyVStack(spacing: 2) {
          ForEach(history.versions, id: \.self, content: row)
        }
      }
      HStack {
        CapsuleButton(
          label: "Done", text: .ink, background: .selected, action: state.closeHistory
        )
        .keyboardShortcut(.cancelAction)
        Spacer()
        if history.version != history.versions.first {
          CapsuleButton(
            label: "Restore", text: .page, background: .ink, action: state.restoreShownVersion)
        }
      }
      .padding(16)
    }
    .padding(.top, 48)
    .frame(width: Sidebar.width)
    .background(Color(nsColor: .side))
  }

  private func row(_ version: PageVersion) -> some View {
    ItemLabel(
      name: version.editedUntil.map(dateFormatter.string) ?? "Earlier",
      preview: version == history.versions.first ? .line("Current version") : nil
    )
    .background(
      Color(nsColor: version == history.version ? .selected : .clear),
      in: RoundedRectangle(cornerRadius: 7)
    )
    .onTapGesture { state.showVersion(version) }
    .accessibilityElement(children: .combine)
    .accessibilityAddTraits(.isButton)
    .padding(.horizontal, 10)
  }
}

private let dateFormatter: DateFormatter = {
  let formatter = DateFormatter()
  formatter.dateStyle = .medium
  formatter.timeStyle = .short
  formatter.doesRelativeDateFormatting = true
  return formatter
}()

struct PastPage: View {
  let state: NotebookState
  let history: ShownHistory

  var body: some View {
    switch history.openedPage {
    case .note(let note, let ink):
      NotePage(state: state, name: history.page.name, note: note, ink: ink, isEditable: false)
    case .whiteboard(let boardView):
      BoardCanvas(boardView: boardView, tool: state.tool)
    }
  }
}
