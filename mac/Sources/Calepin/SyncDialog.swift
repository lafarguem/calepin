import CoreImage.CIFilterBuiltins
import SwiftUI

struct SyncDialog: View {
  let state: NotebookState
  @State private var typedKey = ""

  var body: some View {
    if let recoveryKey = state.recoveryKey {
      Dialog(
        title: "Sync is on", confirmLabel: "Done", confirm: close, cancel: nil,
        content: {
          text("On your phone, tap +, then Sync, and scan this code.")
          QrCode(text: recoveryKey)
            .frame(maxWidth: .infinity)
          Text(recoveryKey)
            .font(.system(size: 13, design: .monospaced))
            .foregroundStyle(Color(nsColor: .ink))
            .textSelection(.enabled)
          text(
            "This is your recovery key. Keep a copy somewhere safe and private: "
              + "it opens your notes, and if every device is lost nothing else can.")
        })
    } else {
      Dialog(
        title: "Sync with another device", confirmLabel: typedKey.isEmpty ? "Start" : "Join",
        isConfirmEnabled: !state.isStartingSync, confirm: { state.startSync(typedKey: typedKey) },
        cancel: close,
        content: {
          text(
            "Notes are encrypted before they leave this Mac. "
              + "If another device already syncs, type its recovery key.")
          DialogField(label: "Recovery key", text: $typedKey)
        })
    }
  }

  private func close() {
    state.isSyncShown = false
  }

  private func text(_ text: String) -> some View {
    Text(text)
      .font(.instrumentSans(size: 13))
      .foregroundStyle(Color(nsColor: .faint))
      .fixedSize(horizontal: false, vertical: true)
  }
}

private struct QrCode: View {
  let text: String

  var body: some View {
    if let image {
      Image(decorative: image, scale: 1)
        .interpolation(.none)
        .resizable()
        .frame(width: 180, height: 180)
        .padding(10)
        .background(.white, in: RoundedRectangle(cornerRadius: 7))
        .accessibilityLabel("Code to scan on your phone")
    }
  }

  private var image: CGImage? {
    let filter = CIFilter.qrCodeGenerator()
    filter.message = Data(text.utf8)
    return filter.outputImage.flatMap { CIContext().createCGImage($0, from: $0.extent) }
  }
}
