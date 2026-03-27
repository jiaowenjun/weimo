import SwiftUI

@MainActor
final class RichMarkdownEditorState: ObservableObject {
    @Published private(set) var markdown: String
    @Published private(set) var stats: MarkdownEditorStats

    private var attributedText: NSAttributedString
    private weak var textView: RichMarkdownEditorView?

    init(markdown: String) {
        let attributedText = RichMarkdownDocument.makeAttributedString(from: markdown)
        let renderedMarkdown = RichMarkdownDocument.markdown(from: attributedText)
        self.attributedText = attributedText
        self.markdown = renderedMarkdown
        self.stats = MemoContent.editorStats(for: renderedMarkdown)
    }

    var canSave: Bool {
        !markdown.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty
    }

    func attach(_ textView: RichMarkdownEditorView) {
        guard self.textView !== textView else { return }
        self.textView = textView
        textView.loadDocument(attributedText)
    }

    func editorDidChange(_ attributedString: NSAttributedString) {
        attributedText = attributedString
        markdown = RichMarkdownDocument.markdown(from: attributedString)
        stats = MemoContent.editorStats(for: markdown)
    }

    func focusEditor() {
        textView?.focus()
    }

    func showFindNavigator() {
        textView?.showFindNavigator()
    }

    func apply(_ action: MarkdownEditAction) {
        textView?.apply(action)
    }
}
