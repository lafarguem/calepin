import AppKit

@MainActor
func alertOnFailure(_ change: () throws -> Void) {
  do {
    try change()
  } catch {
    NSAlert(error: error).runModal()
  }
}
