//
//  MarkdownTextEditor.swift
//  weimo
//

import AppKit
import SwiftUI

/// 供 SwiftUI 绑定 `NSTextView`，以便对选区做 Markdown 加粗/斜体。
final class MarkdownEditorBridge {
    weak var textView: NSTextView?

    func toggleBold() {
        guard let tv = textView else { return }
        MarkdownTextEditor.toggleBold(in: tv)
    }

    func toggleItalic() {
        guard let tv = textView else { return }
        MarkdownTextEditor.toggleItalic(in: tv)
    }
}

struct MarkdownTextEditor: NSViewRepresentable {
    @Binding var text: String
    var bridge: MarkdownEditorBridge

    func makeCoordinator() -> Coordinator {
        Coordinator(self)
    }

    final class Coordinator: NSObject, NSTextViewDelegate {
        var parent: MarkdownTextEditor

        init(_ parent: MarkdownTextEditor) {
            self.parent = parent
        }

        func textDidChange(_ notification: Notification) {
            guard let tv = notification.object as? NSTextView else { return }
            parent.text = tv.string
        }
    }

    func makeNSView(context: Context) -> NSScrollView {
        let scrollView = NSScrollView()
        scrollView.drawsBackground = false
        scrollView.hasVerticalScroller = true
        scrollView.hasHorizontalScroller = false
        scrollView.autohidesScrollers = true
        scrollView.borderType = .noBorder

        let textView = NSTextView()
        textView.drawsBackground = false
        textView.backgroundColor = .clear
        textView.isRichText = false
        textView.importsGraphics = false
        textView.font = .systemFont(ofSize: NSFont.systemFontSize)
        textView.textColor = .labelColor
        textView.isAutomaticQuoteSubstitutionEnabled = false
        textView.isAutomaticDashSubstitutionEnabled = false
        textView.isAutomaticTextReplacementEnabled = false
        textView.delegate = context.coordinator
        textView.string = text
        textView.isHorizontallyResizable = false
        textView.isVerticallyResizable = true
        textView.minSize = NSSize(width: 0, height: 0)
        textView.maxSize = NSSize(width: CGFloat.greatestFiniteMagnitude, height: CGFloat.greatestFiniteMagnitude)
        textView.autoresizingMask = [.width]
        textView.textContainer?.widthTracksTextView = true
        textView.textContainer?.containerSize = NSSize(width: scrollView.contentSize.width, height: .greatestFiniteMagnitude)

        scrollView.documentView = textView
        bridge.textView = textView

        return scrollView
    }

    func updateNSView(_ scrollView: NSScrollView, context: Context) {
        guard let textView = scrollView.documentView as? NSTextView else { return }
        context.coordinator.parent = self
        bridge.textView = textView

        if textView.string != text {
            let selected = textView.selectedRange()
            textView.string = text
            let len = (textView.string as NSString).length
            let clampedLoc = min(selected.location, len)
            let clampedLen = min(selected.length, max(0, len - clampedLoc))
            textView.setSelectedRange(NSRange(location: clampedLoc, length: clampedLen))
        }

        let w = scrollView.contentSize.width
        if w > 0 {
            textView.textContainer?.containerSize = NSSize(width: w, height: .greatestFiniteMagnitude)
        }
    }

    // MARK: - Markdown toggles (UTF-16 ranges)

    static func toggleBold(in textView: NSTextView) {
        applyDelimiter("**", in: textView)
    }

    static func toggleItalic(in textView: NSTextView) {
        let range = textView.selectedRange()
        let full = textView.string as NSString
        guard range.location + range.length <= full.length else { return }

        let selected = full.substring(with: range)
        if selected.hasPrefix("**"), selected.hasSuffix("**"), selected.count >= 4 {
            applyDelimiter("**", in: textView)
            return
        }
        applySingleAsteriskItalic(in: textView)
    }

    private static func applyDelimiter(_ delimiter: String, in textView: NSTextView) {
        let range = textView.selectedRange()
        let full = textView.string as NSString
        let d = delimiter as NSString
        let dLen = d.length

        guard range.location + range.length <= full.length else { return }

        if range.length == 0 {
            let insertion = delimiter + delimiter
            let insLen = (insertion as NSString).length
            textView.insertText(insertion, replacementRange: range)
            let mid = range.location + insLen / 2
            textView.setSelectedRange(NSRange(location: mid, length: 0))
            return
        }

        let selectedNSString = full.substring(with: range) as NSString
        let sLen = selectedNSString.length

        if sLen >= dLen * 2,
           selectedNSString.substring(to: dLen) == delimiter,
           selectedNSString.substring(from: sLen - dLen) == delimiter {
            let inner = selectedNSString.substring(with: NSRange(location: dLen, length: sLen - dLen * 2))
            textView.replaceCharacters(in: range, with: inner)
            let innerLen = (inner as NSString).length
            textView.setSelectedRange(NSRange(location: range.location, length: innerLen))
            return
        }

        let selectedText = full.substring(with: range)
        let wrapped = delimiter + selectedText + delimiter
        textView.replaceCharacters(in: range, with: wrapped)
        let selLen = (selectedText as NSString).length
        textView.setSelectedRange(NSRange(location: range.location + dLen, length: selLen))
    }

    private static func applySingleAsteriskItalic(in textView: NSTextView) {
        let range = textView.selectedRange()
        let full = textView.string as NSString
        guard range.location + range.length <= full.length else { return }

        if range.length == 0 {
            textView.insertText("**", replacementRange: range)
            let mid = range.location + 1
            textView.setSelectedRange(NSRange(location: mid, length: 0))
            return
        }

        let selectedNSString = full.substring(with: range) as NSString
        let sLen = selectedNSString.length
        let selectedText = selectedNSString as String

        if sLen >= 2,
           selectedText.hasPrefix("*"),
           selectedText.hasSuffix("*"),
           !selectedText.hasPrefix("**") {
            let inner = String(selectedText.dropFirst().dropLast())
            textView.replaceCharacters(in: range, with: inner)
            textView.setSelectedRange(NSRange(location: range.location, length: (inner as NSString).length))
            return
        }

        let wrapped = "*" + selectedText + "*"
        textView.replaceCharacters(in: range, with: wrapped)
        textView.setSelectedRange(NSRange(location: range.location + 1, length: sLen))
    }
}
