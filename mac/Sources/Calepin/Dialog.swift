import CalepinCore
import SwiftUI

struct Dialog<Content: View>: View {
  let title: String
  let confirmLabel: String
  var isConfirmEnabled = true
  let confirm: () -> Void
  let cancel: (() -> Void)?
  @ViewBuilder let content: Content

  var body: some View {
    ZStack {
      Color.black.opacity(0.3).padding(-40)
      VStack(alignment: .leading, spacing: 16) {
        Text(title)
          .font(.instrumentSans(size: 16, weight: .semibold))
          .foregroundStyle(Color(nsColor: .ink))
        content
        HStack(spacing: 8) {
          Spacer()
          if let cancel {
            CapsuleButton(label: "Cancel", text: .ink, background: .selected, action: cancel)
              .keyboardShortcut(.cancelAction)
          }
          CapsuleButton(label: confirmLabel, text: .page, background: .ink, action: confirm)
            .disabled(!isConfirmEnabled)
            .opacity(isConfirmEnabled ? 1 : 0.4)
        }
      }
      .padding(20)
      .frame(width: 320)
      .floating(in: RoundedRectangle(cornerRadius: 14))
    }
  }
}

struct CapsuleButton: View {
  let label: String
  let text: NSColor
  let background: NSColor
  let action: () -> Void

  var body: some View {
    Button(action: action) {
      Text(label)
        .font(.instrumentSans(size: 13, weight: .semibold))
        .foregroundStyle(Color(nsColor: text))
        .padding(EdgeInsets(top: 8, leading: 16, bottom: 8, trailing: 16))
        .background(Color(nsColor: background), in: Capsule())
        .contentShape(Capsule())
    }
    .buttonStyle(.plain)
  }
}

struct DialogField: View {
  let label: String
  @Binding var text: String

  var body: some View {
    TextField(label, text: $text)
      .textFieldStyle(.plain)
      .font(.instrumentSans(size: 14))
      .foregroundStyle(Color(nsColor: .ink))
      .padding(10)
      .overlay(RoundedRectangle(cornerRadius: 7).stroke(Color(nsColor: .symbol)))
  }
}

struct DeletionDialog: View {
  let state: NotebookState
  let row: Row
  let question: String

  var body: some View {
    Dialog(
      title: question, confirmLabel: "Delete", confirm: delete,
      cancel: { state.askedDeletion = nil }, content: {})
  }

  private func delete() {
    if state.askedDeletion != nil {
      state.delete(row.item)
    }
  }
}

struct NameDialog: View {
  @Bindable var state: NotebookState
  let naming: Naming
  @FocusState private var isNameFocused: Bool

  var body: some View {
    Dialog(
      title: naming.title, confirmLabel: "Save", isConfirmEnabled: !state.typedName.isEmpty,
      confirm: save, cancel: { state.naming = nil },
      content: {
        DialogField(label: "Name", text: $state.typedName)
          .focused($isNameFocused)
          .onSubmit(save)
          .onAppear { isNameFocused = true }
      })
  }

  private func save() {
    if !state.typedName.isEmpty {
      state.save(naming, name: state.typedName)
    }
  }
}
