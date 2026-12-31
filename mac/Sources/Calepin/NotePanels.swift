import CalepinCore
import Observation
import SwiftUI

@MainActor
@Observable
final class NotePanels {
  var linkSearch: SearchState?
  var draftFrame = CGRect.zero
  @ObservationIgnored var chooseLink: (Item) -> Void = { _ in }
  @ObservationIgnored var addSketch: () -> Void = {}
}

struct LinkSuggestionsPanel: View {
  let search: SearchState
  let draftFrame: CGRect
  let choose: (Item) -> Void

  private let width: CGFloat = 320
  private let maxHeight: CGFloat = 240
  private let gap: CGFloat = 6

  var body: some View {
    GeometryReader { editor in
      let opensUpwards = draftFrame.maxY + gap + maxHeight > editor.size.height
      FoundPages(search: search, maxHeight: maxHeight, choose: choose)
        .padding(.top, 10)
        .frame(width: width)
        .floating(in: RoundedRectangle(cornerRadius: 14))
        .padding(.leading, max(min(draftFrame.minX, editor.size.width - width - gap), 0))
        .padding(.top, opensUpwards ? 0 : draftFrame.maxY + gap)
        .padding(.bottom, opensUpwards ? editor.size.height - draftFrame.minY + gap : 0)
        .frame(
          maxWidth: .infinity, maxHeight: .infinity,
          alignment: opensUpwards ? .bottomLeading : .topLeading)
    }
  }
}
