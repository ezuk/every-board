import SwiftUI

/// Where the text of a game can be pasted.
struct PasteSheet: View {
    @Environment(\.dismiss) private var dismiss
    let open: (String) -> Void
    @State private var text = ""

    var body: some View {
        NavigationStack {
            VStack(alignment: .leading, spacing: 12) {
                Text("Paste the text of a .lud file here.")
                    .foregroundStyle(Palette.quiet.color)
                TextEditor(text: $text)
                    .font(.callout.monospaced())
                    .autocorrectionDisabled()
                    .textInputAutocapitalization(.never)
                    .scrollContentBackground(.hidden)
                    .background(Palette.soft.color, in: .rect(cornerRadius: 14))
                    .accessibilityLabel("Game text")
                PasteButton(payloadType: String.self) { strings in
                    text = strings.joined(separator: "\n")
                }
            }
            .padding(20)
            .background(Palette.sheet.color)
            .sheetTitle("Paste a game")
            .toolbar {
                ToolbarItem(placement: .cancellationAction) { Button("Cancel") { dismiss() } }
                ToolbarItem(placement: .confirmationAction) {
                    Button("Open") {
                        open(text)
                        dismiss()
                    }
                    .disabled(text.allSatisfy(\.isWhitespace))
                }
            }
        }
        .presentationBackground(Palette.sheet.color)
    }
}
