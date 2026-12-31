import CalepinCore
import SwiftUI
import UniformTypeIdentifiers

extension UTType {
  static let calepinItem = UTType(exportedAs: "fr.lafarguem.calepin.item")
}

struct RowDrop: DropDelegate {
  let state: NotebookState
  let folderId: String?

  func validateDrop(info: DropInfo) -> Bool {
    info.hasItemsConforming(to: [.calepinItem]) && state.dropDestination(inFolder: folderId) != nil
  }

  func dropEntered(info: DropInfo) {
    state.hoveredFolderId = folderId
  }

  func dropUpdated(info: DropInfo) -> DropProposal? {
    DropProposal(operation: .move)
  }

  func dropExited(info: DropInfo) {
    if state.hoveredFolderId == folderId {
      state.hoveredFolderId = nil
    }
  }

  func performDrop(info: DropInfo) -> Bool {
    state.dropDraggedItem(inFolder: folderId)
  }
}
