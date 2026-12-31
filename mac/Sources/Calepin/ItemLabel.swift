import CalepinCore
import SwiftUI

struct ItemLabel: View {
  let name: String
  var pageCount: UInt32?
  let preview: PagePreview?

  var body: some View {
    HStack(spacing: 12) {
      VStack(alignment: .leading, spacing: 0) {
        Text(name)
          .font(.instrumentSans(size: 14, weight: pageCount == nil ? .medium : .bold))
          .foregroundStyle(Color(nsColor: .ink))
        if case .line(let line) = preview, !line.isEmpty {
          Text(line)
            .font(.instrumentSans(size: 12))
            .foregroundStyle(Color(nsColor: .faint))
        }
      }
      .lineLimit(1)
      Spacer(minLength: 0)
      if let pageCount {
        Text("\(pageCount)")
          .font(.instrumentSans(size: 12))
          .foregroundStyle(Color(nsColor: .faint))
      }
      if case .picture(let lines) = preview {
        LineDrawing(lines: lines, lineWidth: 1)
          .foregroundStyle(Color(nsColor: .ink))
          .frame(width: PagePreview.pictureSize.width, height: PagePreview.pictureSize.height)
          .padding(4)
          .background(Color(nsColor: .page), in: RoundedRectangle(cornerRadius: 6))
          .overlay(RoundedRectangle(cornerRadius: 6).strokeBorder(Color(nsColor: .line)))
      }
    }
    .padding(EdgeInsets(top: 6, leading: 10, bottom: 6, trailing: 10))
    .frame(minHeight: 44)
    .contentShape(Rectangle())
  }
}
