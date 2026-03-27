import SwiftUI
import os.signpost

private let richMarkdownEditorPerformanceLog = OSLog(
    subsystem: "com.weimo.mac",
    category: .pointsOfInterest
)

private struct SendableAttributedSnapshot: @unchecked Sendable {
    let value: NSAttributedString
}

@MainActor
final class RichMarkdownEditorState: ObservableObject {
    @Published private(set) var markdown: String
    @Published private(set) var stats: MarkdownEditorStats

    private var attributedText: NSAttributedString
    private weak var textView: RichMarkdownEditorView?
    private var serializationTask: Task<Void, Never>?
    private var serializationGeneration = 0

    init(markdown: String) {
        let attributedText = RichMarkdownDocument.makeAttributedString(from: markdown)
        let renderedMarkdown = RichMarkdownDocument.markdown(from: attributedText)
        self.attributedText = attributedText
        self.markdown = renderedMarkdown
        self.stats = MemoContent.editorStats(for: renderedMarkdown)
    }

    deinit {
        serializationTask?.cancel()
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
        scheduleSerialization()
    }

    func commitPendingChanges() async {
        scheduleSerialization(immediate: true)
        await serializationTask?.value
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

    private func scheduleSerialization(immediate: Bool = false) {
        serializationTask?.cancel()
        serializationGeneration += 1
        let generation = serializationGeneration
        let snapshot = SendableAttributedSnapshot(
            value: NSAttributedString(attributedString: attributedText)
        )

        serializationTask = Task.detached(priority: .userInitiated) { [weak self] in
            if !immediate {
                try? await Task.sleep(for: .milliseconds(90))
            }
            guard !Task.isCancelled else { return }

            let signpostID = OSSignpostID(log: richMarkdownEditorPerformanceLog)
            os_signpost(
                .begin,
                log: richMarkdownEditorPerformanceLog,
                name: "EditorSerialize",
                signpostID: signpostID
            )
            let markdown = RichMarkdownDocument.markdown(from: snapshot.value)
            let stats = MemoContent.editorStats(for: markdown)
            os_signpost(
                .end,
                log: richMarkdownEditorPerformanceLog,
                name: "EditorSerialize",
                signpostID: signpostID
            )

            await MainActor.run {
                guard let self, generation == self.serializationGeneration else { return }
                self.markdown = markdown
                self.stats = stats
            }
        }
    }
}
