import AppKit
import SwiftUI

struct RichMarkdownEditor: NSViewRepresentable {
    @ObservedObject var state: RichMarkdownEditorState
    let accessibilityIdentifier: String

    func makeNSView(context: Context) -> RichMarkdownEditorView {
        let editorView = RichMarkdownEditorView(accessibilityIdentifier: accessibilityIdentifier)
        editorView.onDocumentChange = { [weak state] attributedString in
            state?.editorDidChange(attributedString)
        }
        state.attach(editorView)
        return editorView
    }

    func updateNSView(_ nsView: RichMarkdownEditorView, context: Context) {
        state.attach(nsView)
    }
}

final class RichMarkdownEditorView: NSScrollView, NSTextViewDelegate {
    var onDocumentChange: ((NSAttributedString) -> Void)?

    private let textView: NSTextView
    private var isApplyingProgrammaticChange = false

    init(accessibilityIdentifier: String) {
        self.textView = NSTextView(usingTextLayoutManager: true)
        super.init(frame: .zero)
        configure(accessibilityIdentifier: accessibilityIdentifier)
    }

    @available(*, unavailable)
    required init?(coder: NSCoder) {
        fatalError("init(coder:) has not been implemented")
    }

    func loadDocument(_ attributedString: NSAttributedString) {
        apply(
            RichMarkdownDocument.EditingResult(
                attributedString: attributedString,
                selectedRange: NSRange(location: attributedString.length, length: 0)
            ),
            notifyChange: false
        )
    }

    func apply(_ action: MarkdownEditAction) {
        if textView.selectedRange().length == 0 {
            switch action {
            case .bold:
                RichMarkdownDocument.setTypingInlineStyle(.bold, on: textView)
                return
            case .italic:
                RichMarkdownDocument.setTypingInlineStyle(.italic, on: textView)
                return
            case .inlineCode:
                RichMarkdownDocument.setTypingInlineStyle(.inlineCode, on: textView)
                return
            default:
                break
            }
        }

        let result = RichMarkdownDocument.editingResult(
            applying: action,
            to: textView.attributedString(),
            selectedRange: textView.selectedRange()
        )
        apply(result)
    }

    func showFindNavigator() {
        let menuItem = NSMenuItem(title: "", action: nil, keyEquivalent: "")
        menuItem.tag = Int(NSFindPanelAction.showFindPanel.rawValue)
        textView.performFindPanelAction(menuItem)
    }

    func focus() {
        window?.makeFirstResponder(textView)
    }

    func textDidChange(_ notification: Notification) {
        guard !isApplyingProgrammaticChange else { return }

        if let normalized = RichMarkdownDocument.normalizedEditingResult(
            in: textView.attributedString(),
            selectedRange: textView.selectedRange()
        ) {
            apply(normalized, notifyChange: false)
        }

        updateTypingAttributes()
        onDocumentChange?(textView.attributedString())
    }

    func textView(_ textView: NSTextView, doCommandBy commandSelector: Selector) -> Bool {
        if commandSelector == #selector(NSResponder.insertNewline(_:)) {
            if let result = RichMarkdownDocument.insertNewlineResult(
                in: textView.attributedString(),
                selectedRange: textView.selectedRange()
            ) {
                apply(result)
                return true
            }
        }

        if commandSelector == #selector(NSResponder.deleteBackward(_:)) {
            if let result = RichMarkdownDocument.deleteBackwardResult(
                in: textView.attributedString(),
                selectedRange: textView.selectedRange()
            ) {
                apply(result)
                return true
            }
        }

        return false
    }

    private func configure(accessibilityIdentifier: String) {
        borderType = .noBorder
        hasVerticalScroller = true
        hasHorizontalScroller = false
        autohidesScrollers = true
        drawsBackground = false
        scrollerStyle = .overlay

        textView.delegate = self
        textView.drawsBackground = false
        textView.backgroundColor = .clear
        textView.usesFindPanel = true
        textView.usesFindBar = true
        textView.allowsUndo = true
        textView.importsGraphics = false
        textView.isRichText = true
        textView.isAutomaticQuoteSubstitutionEnabled = false
        textView.isAutomaticDashSubstitutionEnabled = false
        textView.isAutomaticDataDetectionEnabled = false
        textView.isAutomaticLinkDetectionEnabled = false
        textView.isAutomaticTextReplacementEnabled = false
        textView.usesAdaptiveColorMappingForDarkAppearance = true
        textView.isVerticallyResizable = true
        textView.isHorizontallyResizable = false
        textView.autoresizingMask = [.width]
        textView.textContainerInset = NSSize(width: 16, height: 16)
        textView.setAccessibilityIdentifier(accessibilityIdentifier)

        textView.textContainer?.containerSize = NSSize(
            width: CGFloat.greatestFiniteMagnitude,
            height: CGFloat.greatestFiniteMagnitude
        )
        textView.textContainer?.widthTracksTextView = true
        textView.insertionPointColor = WeimoTheme.NSColors.primary
        textView.typingAttributes = [
            .font: NSFont.systemFont(ofSize: 16),
            .foregroundColor: WeimoTheme.NSColors.foreground,
        ]

        documentView = textView
    }

    private func apply(
        _ result: RichMarkdownDocument.EditingResult,
        notifyChange: Bool = true
    ) {
        isApplyingProgrammaticChange = true
        textView.textStorage?.setAttributedString(result.attributedString)
        textView.setSelectedRange(result.selectedRange)
        updateTypingAttributes()
        isApplyingProgrammaticChange = false

        if notifyChange {
            onDocumentChange?(textView.attributedString())
        }
    }

    private func updateTypingAttributes() {
        guard let textStorage = textView.textStorage, textStorage.length > 0 else {
            textView.typingAttributes = [
                .font: NSFont.systemFont(ofSize: 16),
                .foregroundColor: WeimoTheme.NSColors.foreground,
            ]
            return
        }

        let location = max(min(textView.selectedRange().location - 1, textStorage.length - 1), 0)
        var attributes = textStorage.attributes(at: location, effectiveRange: nil)
        attributes.removeValue(forKey: .richMarkdownBlockKind)
        attributes.removeValue(forKey: .richMarkdownHeadingLevel)
        attributes.removeValue(forKey: .richMarkdownListNumber)
        attributes.removeValue(forKey: .richMarkdownTaskCompleted)
        attributes.removeValue(forKey: .richMarkdownCodeLanguage)
        attributes.removeValue(forKey: .richMarkdownSentinel)
        textView.typingAttributes = attributes
    }
}
