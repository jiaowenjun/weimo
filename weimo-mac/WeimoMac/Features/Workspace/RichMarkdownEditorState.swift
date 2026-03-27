import SwiftUI

@MainActor
final class RichMarkdownEditorState: ObservableObject {
    @Published private(set) var markdown: String
    @Published private(set) var stats: MarkdownEditorStats

    private var attributedText: NSAttributedString
    private weak var textView: RichMarkdownEditorView?

    init(markdown: String) {
        let attributedText = RichMarkdownDocument.makeAttributedString(from: markdown)
        self.attributedText = attributedText
        self.markdown = RichMarkdownDocument.markdown(from: attributedText)
        self.stats = MemoContent.editorStats(for: self.markdown)
    }

    var canSave: Bool {
        !markdown.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    func attach(_ textView: RichMarkdownEditorView) {
        self.textView = textView
        textView.loadDocument(attributedText)
    }

    func editorDidChange(_ attributedString: NSAttributedString) {
        attributedText = attributedString
        markdown = RichMarkdownDocument.markdown(from: attributedString)
        stats = MemoContent.editorStats(for: markdown)
    }

    func focusEditor() {
        textView?.window?.makeFirstResponder(textView)
    }

    func showFindNavigator() {
        textView?.showFindNavigator()
    }

    func apply(_ action: MarkdownEditAction) {
        textView?.apply(action)
    }
}
