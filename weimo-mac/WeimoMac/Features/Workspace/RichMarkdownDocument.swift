import AppKit

enum RichMarkdownDocument {
    struct EditingResult {
        let attributedString: NSAttributedString
        let selectedRange: NSRange
    }

    private static let emptyContentSentinel = "\u{200B}"

    static func makeAttributedString(from markdown: String) -> NSAttributedString {
        let normalized = markdown.replacingOccurrences(of: "\r\n", with: "\n")
        let rawLines = normalized.isEmpty ? [""] : normalized.components(separatedBy: "\n")
        var lines: [RichMarkdownLine] = []
        var insideCodeBlock = false
        var codeBlockLanguage: String?
        var emittedCodeLine = false

        for rawLine in rawLines {
            let trimmed = rawLine.trimmingCharacters(in: .whitespaces)

            if insideCodeBlock {
                if trimmed.hasPrefix("```") {
                    if !emittedCodeLine {
                        lines.append(
                            RichMarkdownLine(
                                kind: .codeBlock(language: codeBlockLanguage),
                                content: NSAttributedString(string: "")
                            )
                        )
                    }

                    insideCodeBlock = false
                    codeBlockLanguage = nil
                    emittedCodeLine = false
                    continue
                }

                lines.append(
                    RichMarkdownLine(
                        kind: .codeBlock(language: codeBlockLanguage),
                        content: NSAttributedString(string: rawLine)
                    )
                )
                emittedCodeLine = true
                continue
            }

            if trimmed.hasPrefix("```") {
                insideCodeBlock = true
                emittedCodeLine = false
                let language = String(trimmed.dropFirst(3)).trimmingCharacters(in: .whitespaces)
                codeBlockLanguage = language.isEmpty ? nil : language
                continue
            }

            lines.append(parseMarkdownLine(rawLine))
        }

        if insideCodeBlock, !emittedCodeLine {
            lines.append(
                RichMarkdownLine(
                    kind: .codeBlock(language: codeBlockLanguage),
                    content: NSAttributedString(string: "")
                )
            )
        }

        let document = NSMutableAttributedString()

        for (index, line) in lines.enumerated() {
            document.append(
                makeDisplayLine(
                    for: line,
                    appendingNewline: index < lines.count - 1
                )
            )
        }

        return document
    }

    static func markdown(from attributedString: NSAttributedString) -> String {
        let nsString = attributedString.string as NSString
        guard nsString.length > 0 else { return "" }

        let lineContexts = lineContexts(in: nsString, intersecting: NSRange(location: 0, length: nsString.length))
        var rawLines: [String] = []
        var index = 0

        while index < lineContexts.count {
            let context = lineContexts[index]
            let attributedLine = attributedString.attributedSubstring(from: context.contentRange)
            let line = modelLine(from: attributedLine)

            switch line.kind {
            case let .codeBlock(language):
                let fence = "```" + (language ?? "")
                rawLines.append(fence)

                var codeIndex = index
                while codeIndex < lineContexts.count {
                    let codeContext = lineContexts[codeIndex]
                    let codeAttributedLine = attributedString.attributedSubstring(from: codeContext.contentRange)
                    let codeLine = modelLine(from: codeAttributedLine)

                    guard case .codeBlock = codeLine.kind else { break }

                    rawLines.append(codeLine.content.string)
                    codeIndex += 1
                }

                rawLines.append("```")
                index = codeIndex

            default:
                rawLines.append(markdownLine(for: line))
                index += 1
            }
        }

        return rawLines.joined(separator: "\n")
    }

    static func normalizedEditingResult(
        in attributedString: NSAttributedString,
        selectedRange: NSRange
    ) -> EditingResult? {
        let mutable = NSMutableAttributedString(attributedString: attributedString)
        let originalString = attributedString.string as NSString
        let contexts = lineContexts(
            in: originalString,
            intersecting: selectedRange.length == 0
                ? NSRange(location: max(min(selectedRange.location, originalString.length), 0), length: 0)
                : selectedRange
        )

        guard !contexts.isEmpty else { return nil }

        var updatedSelection = clamp(selection: selectedRange, to: mutable.length)
        var changed = false

        for context in contexts.reversed() {
            let attributedLine = mutable.attributedSubstring(from: context.contentRange)
            let line = modelLine(from: attributedLine)

            if case .codeBlock = line.kind {
                continue
            }

            let normalizedLine = parseMarkdownLine(markdownLine(for: line))
            let replacement = makeDisplayLine(
                for: normalizedLine,
                appendingNewline: context.hasTrailingNewline
            )

            if replacement.isEqual(to: mutable.attributedSubstring(from: context.fullRange)) {
                continue
            }

            changed = true
            let oldLength = context.fullRange.length
            let newLength = replacement.length
            let wasCaretAtLineEnd = updatedSelection.length == 0
                && updatedSelection.location == context.contentRange.location + context.contentRange.length

            mutable.replaceCharacters(in: context.fullRange, with: replacement)

            if updatedSelection.location > context.fullRange.location + oldLength {
                updatedSelection.location += newLength - oldLength
            } else if NSLocationInRange(updatedSelection.location, context.fullRange) || wasCaretAtLineEnd {
                if wasCaretAtLineEnd {
                    updatedSelection.location = context.fullRange.location + newLength - (context.hasTrailingNewline ? 1 : 0)
                } else {
                    updatedSelection.location = min(
                        context.fullRange.location + min(updatedSelection.location - context.fullRange.location, newLength),
                        context.fullRange.location + max(newLength - (context.hasTrailingNewline ? 1 : 0), 0)
                    )
                }
            }
        }

        guard changed else { return nil }

        return EditingResult(
            attributedString: mutable,
            selectedRange: clamp(selection: updatedSelection, to: mutable.length)
        )
    }

    static func editingResult(
        applying action: MarkdownEditAction,
        to attributedString: NSAttributedString,
        selectedRange: NSRange
    ) -> EditingResult {
        switch action {
        case .bold:
            return applyInlineStyle(.bold, to: attributedString, selectedRange: selectedRange)
        case .italic:
            return applyInlineStyle(.italic, to: attributedString, selectedRange: selectedRange)
        case .inlineCode:
            return applyInlineStyle(.inlineCode, to: attributedString, selectedRange: selectedRange)
        case .heading:
            return applyBlockTransform(.heading(level: 1), to: attributedString, selectedRange: selectedRange)
        case .quote:
            return applyBlockTransform(.quote, to: attributedString, selectedRange: selectedRange)
        case .bulletList:
            return applyBlockTransform(.unorderedList, to: attributedString, selectedRange: selectedRange)
        case .taskList:
            return applyBlockTransform(.taskList(isCompleted: false), to: attributedString, selectedRange: selectedRange)
        case .codeBlock:
            return applyBlockTransform(.codeBlock(language: nil), to: attributedString, selectedRange: selectedRange)
        }
    }

    static func insertNewlineResult(
        in attributedString: NSAttributedString,
        selectedRange: NSRange
    ) -> EditingResult? {
        guard selectedRange.length == 0 else { return nil }

        let nsString = attributedString.string as NSString
        let context = currentLineContext(in: nsString, selection: selectedRange)
        let attributedLine = attributedString.attributedSubstring(from: context.contentRange)
        let line = modelLine(from: attributedLine)

        let nextKind: RichMarkdownLineKind

        switch line.kind {
        case .unorderedList:
            nextKind = .unorderedList
        case let .orderedList(number):
            nextKind = .orderedList(number: number + 1)
        case .taskList:
            nextKind = .taskList(isCompleted: false)
        case .quote:
            nextKind = .quote
        case let .codeBlock(language):
            nextKind = .codeBlock(language: language)
        default:
            return nil
        }

        let contentRange = contentRange(in: attributedLine, for: line.kind)
        let caretInContent = max(
            min(selectedRange.location - context.contentRange.location - displayPrefixLength(for: line.kind), contentRange.length),
            0
        )

        let currentContent = semanticContent(from: attributedLine, range: contentRange)
        let firstContent = currentContent.attributedSubstring(
            from: NSRange(location: 0, length: caretInContent)
        )
        let secondContent = currentContent.attributedSubstring(
            from: NSRange(location: caretInContent, length: currentContent.length - caretInContent)
        )

        let isEmptyBlock = currentContent.string.isEmpty

        if isEmptyBlock {
            let replacement = makeDisplayLine(
                for: RichMarkdownLine(kind: .paragraph, content: NSAttributedString(string: "")),
                appendingNewline: context.hasTrailingNewline
            )
            let mutable = NSMutableAttributedString(attributedString: attributedString)
            mutable.replaceCharacters(in: context.fullRange, with: replacement)

            return EditingResult(
                attributedString: mutable,
                selectedRange: NSRange(location: context.fullRange.location, length: 0)
            )
        }

        let firstLine = makeDisplayLine(
            for: RichMarkdownLine(kind: line.kind, content: firstContent),
            appendingNewline: true
        )
        let secondLine = makeDisplayLine(
            for: RichMarkdownLine(kind: nextKind, content: secondContent),
            appendingNewline: context.hasTrailingNewline
        )
        let replacement = NSMutableAttributedString(attributedString: firstLine)
        replacement.append(secondLine)

        let mutable = NSMutableAttributedString(attributedString: attributedString)
        mutable.replaceCharacters(in: context.fullRange, with: replacement)

        let newCaret = context.fullRange.location + firstLine.length + displayPrefixLength(for: nextKind)
        return EditingResult(
            attributedString: mutable,
            selectedRange: NSRange(location: newCaret, length: 0)
        )
    }

    static func deleteBackwardResult(
        in attributedString: NSAttributedString,
        selectedRange: NSRange
    ) -> EditingResult? {
        guard selectedRange.length == 0 else { return nil }

        let nsString = attributedString.string as NSString
        let context = currentLineContext(in: nsString, selection: selectedRange)
        let attributedLine = attributedString.attributedSubstring(from: context.contentRange)
        let line = modelLine(from: attributedLine)

        switch line.kind {
        case .heading, .quote, .unorderedList, .orderedList, .taskList, .codeBlock:
            break
        default:
            return nil
        }

        let logicalLineStart = context.contentRange.location + displayPrefixLength(for: line.kind)
        guard selectedRange.location <= logicalLineStart else { return nil }

        let replacement = makeDisplayLine(
            for: RichMarkdownLine(kind: .paragraph, content: line.content),
            appendingNewline: context.hasTrailingNewline
        )

        let mutable = NSMutableAttributedString(attributedString: attributedString)
        mutable.replaceCharacters(in: context.fullRange, with: replacement)

        return EditingResult(
            attributedString: mutable,
            selectedRange: NSRange(location: context.fullRange.location, length: 0)
        )
    }

    @MainActor
    static func setTypingInlineStyle(
        _ style: RichMarkdownInlineStyle,
        on textView: NSTextView
    ) {
        var currentStyle = inlineStyle(from: textView.typingAttributes)

        if style == .inlineCode {
            currentStyle = [.inlineCode]
        } else {
            currentStyle.remove(.inlineCode)
            currentStyle.insert(style)
        }

        var typingAttributes = textView.typingAttributes
        if currentStyle.isEmpty {
            typingAttributes.removeValue(forKey: .richMarkdownInlineStyle)
        } else {
            typingAttributes[.richMarkdownInlineStyle] = currentStyle.rawValue
        }
        textView.typingAttributes = typingAttributes
    }

    static func defaultTypingAttributes() -> [NSAttributedString.Key: Any] {
        baseContentAttributes(for: .paragraph)
    }

    private static func applyInlineStyle(
        _ style: RichMarkdownInlineStyle,
        to attributedString: NSAttributedString,
        selectedRange: NSRange
    ) -> EditingResult {
        guard selectedRange.length > 0 else {
            return EditingResult(
                attributedString: attributedString,
                selectedRange: selectedRange
            )
        }

        let mutable = NSMutableAttributedString(attributedString: attributedString)
        let nsString = mutable.string as NSString
        let contexts = lineContexts(in: nsString, intersecting: selectedRange)

        mutable.beginEditing()
        mutable.enumerateAttribute(.richMarkdownInlineStyle, in: selectedRange) { value, range, _ in
            let current = inlineStyle(from: value)
            let next: RichMarkdownInlineStyle

            if style == .inlineCode {
                next = [.inlineCode]
            } else {
                var updated = current
                updated.remove(.inlineCode)
                updated.insert(style)
                next = updated
            }

            if next.isEmpty {
                mutable.removeAttribute(.richMarkdownInlineStyle, range: range)
            } else {
                mutable.addAttribute(.richMarkdownInlineStyle, value: next.rawValue, range: range)
            }
        }
        mutable.endEditing()

        restyle(contexts: contexts, in: mutable)

        return EditingResult(
            attributedString: mutable,
            selectedRange: selectedRange
        )
    }

    private static func applyBlockTransform(
        _ transform: RichMarkdownBlockTransform,
        to attributedString: NSAttributedString,
        selectedRange: NSRange
    ) -> EditingResult {
        let mutable = NSMutableAttributedString(attributedString: attributedString)
        let nsString = mutable.string as NSString
        let contexts = lineContexts(
            in: nsString,
            intersecting: selectedRange.length == 0
                ? NSRange(location: min(selectedRange.location, nsString.length), length: 0)
                : selectedRange
        )

        var updatedSelection = clamp(selection: selectedRange, to: mutable.length)

        for (offset, context) in contexts.reversed().enumerated() {
            let attributedLine = mutable.attributedSubstring(from: context.contentRange)
            let line = modelLine(from: attributedLine)

            let newKind: RichMarkdownLineKind
            switch transform {
            case let .heading(level):
                newKind = .heading(level: level)
            case .quote:
                newKind = .quote
            case .unorderedList:
                newKind = .unorderedList
            case let .taskList(isCompleted):
                newKind = .taskList(isCompleted: isCompleted)
            case let .codeBlock(language):
                newKind = .codeBlock(language: language)
            }

            let replacement = makeDisplayLine(
                for: RichMarkdownLine(kind: newKind, content: line.content),
                appendingNewline: context.hasTrailingNewline
            )
            mutable.replaceCharacters(in: context.fullRange, with: replacement)

            if offset == contexts.count - 1, selectedRange.length == 0 {
                updatedSelection.location = context.fullRange.location + displayPrefixLength(for: newKind)
            }
        }

        return EditingResult(
            attributedString: mutable,
            selectedRange: clamp(selection: updatedSelection, to: mutable.length)
        )
    }

    private static func restyle(
        contexts: [RichMarkdownLineContext],
        in mutable: NSMutableAttributedString
    ) {
        for context in contexts.reversed() {
            guard context.contentRange.location + context.contentRange.length <= mutable.length else { continue }
            let attributedLine = mutable.attributedSubstring(from: context.contentRange)
            let line = modelLine(from: attributedLine)
            let replacement = makeDisplayLine(
                for: line,
                appendingNewline: context.hasTrailingNewline
            )
            mutable.replaceCharacters(in: context.fullRange, with: replacement)
        }
    }

    private static func parseMarkdownLine(_ line: String) -> RichMarkdownLine {
        if line.isEmpty {
            return RichMarkdownLine(kind: .blank, content: NSAttributedString(string: ""))
        }

        if isTagLine(line) {
            return RichMarkdownLine(
                kind: .tagLine,
                content: NSAttributedString(string: line)
            )
        }

        if let heading = parseHeading(line) {
            return RichMarkdownLine(
                kind: .heading(level: heading.level),
                content: parseInlineContent(heading.content)
            )
        }

        if let task = parseTaskList(line) {
            return RichMarkdownLine(
                kind: .taskList(isCompleted: task.isCompleted),
                content: parseInlineContent(task.content)
            )
        }

        if let ordered = parseOrderedList(line) {
            return RichMarkdownLine(
                kind: .orderedList(number: ordered.number),
                content: parseInlineContent(ordered.content)
            )
        }

        if let unordered = parseUnorderedList(line) {
            return RichMarkdownLine(
                kind: .unorderedList,
                content: parseInlineContent(unordered)
            )
        }

        if let quote = parseQuote(line) {
            return RichMarkdownLine(
                kind: .quote,
                content: parseInlineContent(quote)
            )
        }

        return RichMarkdownLine(
            kind: .paragraph,
            content: parseInlineContent(line)
        )
    }

    private static func markdownLine(for line: RichMarkdownLine) -> String {
        switch line.kind {
        case .blank:
            return ""
        case .paragraph:
            return serializeInlineContent(line.content)
        case let .heading(level):
            return String(repeating: "#", count: level) + " " + serializeInlineContent(line.content)
        case .quote:
            return "> " + serializeInlineContent(line.content)
        case .unorderedList:
            return "- " + serializeInlineContent(line.content)
        case let .orderedList(number):
            return "\(number). " + serializeInlineContent(line.content)
        case let .taskList(isCompleted):
            return "- [\(isCompleted ? "x" : " ")] " + serializeInlineContent(line.content)
        case .codeBlock:
            return line.content.string
        case .tagLine:
            return line.content.string
        }
    }

    private static func modelLine(from attributedLine: NSAttributedString) -> RichMarkdownLine {
        let string = attributedLine.string.replacingOccurrences(of: emptyContentSentinel, with: "")
        guard !string.isEmpty else {
            if let kind = blockKind(from: attributedLine) {
                return RichMarkdownLine(kind: kind, content: NSAttributedString(string: ""))
            }
            return RichMarkdownLine(kind: .blank, content: NSAttributedString(string: ""))
        }

        let kind = blockKind(from: attributedLine) ?? .paragraph
        let range = contentRange(in: attributedLine, for: kind)
        let content = semanticContent(from: attributedLine, range: range)
        return RichMarkdownLine(kind: kind, content: content)
    }

    private static func makeDisplayLine(
        for line: RichMarkdownLine,
        appendingNewline: Bool
    ) -> NSAttributedString {
        switch line.kind {
        case .blank:
            return NSAttributedString(string: appendingNewline ? "\n" : "")
        default:
            break
        }

        let prefix = displayPrefix(for: line.kind)
        let content = displayContent(for: line)
        let attributed = NSMutableAttributedString(string: prefix)
        let prefixRange = NSRange(location: 0, length: attributed.length)
        attributed.append(content)

        let fullRange = NSRange(location: 0, length: attributed.length)
        if fullRange.length > 0 {
            attributed.addAttributes(blockAttributes(for: line.kind), range: fullRange)
            attributed.addAttributes(semanticAttributes(for: line.kind), range: fullRange)
        }

        if prefixRange.length > 0 {
            attributed.addAttributes(prefixAttributes(for: line.kind), range: prefixRange)
        }

        if appendingNewline {
            attributed.append(NSAttributedString(string: "\n"))
        }

        return attributed
    }

    private static func displayContent(for line: RichMarkdownLine) -> NSAttributedString {
        let mutable = NSMutableAttributedString(
            attributedString: sanitizedSemanticContent(line.content)
        )

        if mutable.length == 0 && needsSentinel(for: line.kind) {
            mutable.append(sentinelContent())
        }

        let fullRange = NSRange(location: 0, length: mutable.length)
        if fullRange.length > 0 {
            mutable.addAttributes(baseContentAttributes(for: line.kind), range: fullRange)

            mutable.enumerateAttribute(.richMarkdownInlineStyle, in: fullRange) { value, range, _ in
                let inlineStyle = inlineStyle(from: value)
                mutable.addAttributes(
                    contentAttributes(for: line.kind, inlineStyle: inlineStyle),
                    range: range
                )
            }
        }

        return mutable
    }

    private static func semanticContent(
        from attributedLine: NSAttributedString,
        range: NSRange
    ) -> NSAttributedString {
        guard range.length > 0 else { return NSAttributedString(string: "") }

        let mutable = NSMutableAttributedString()
        let nsString = attributedLine.string as NSString
        var cursor = range.location

        while cursor < NSMaxRange(range) {
            let attributes = attributedLine.attributes(at: cursor, effectiveRange: nil)
            let inlineStyle = inlineStyle(from: attributes)
            let characterRange = nsString.rangeOfComposedCharacterSequence(at: cursor)
            let text = nsString.substring(with: characterRange)

            if text != emptyContentSentinel {
                let piece = NSMutableAttributedString(string: text)
                if !inlineStyle.isEmpty {
                    piece.addAttribute(.richMarkdownInlineStyle, value: inlineStyle.rawValue, range: NSRange(location: 0, length: piece.length))
                }
                mutable.append(piece)
            }

            cursor = NSMaxRange(characterRange)
        }

        return mutable
    }

    private static func sanitizedSemanticContent(_ content: NSAttributedString) -> NSAttributedString {
        let mutable = NSMutableAttributedString()
        let nsString = content.string as NSString
        var cursor = 0

        while cursor < nsString.length {
            let attributes = content.attributes(at: cursor, effectiveRange: nil)
            let inlineStyle = inlineStyle(from: attributes)
            let characterRange = nsString.rangeOfComposedCharacterSequence(at: cursor)
            let text = nsString.substring(with: characterRange)

            if text != "\n" && text != emptyContentSentinel {
                let piece = NSMutableAttributedString(string: text)
                if !inlineStyle.isEmpty {
                    piece.addAttribute(.richMarkdownInlineStyle, value: inlineStyle.rawValue, range: NSRange(location: 0, length: piece.length))
                }
                mutable.append(piece)
            }

            cursor = NSMaxRange(characterRange)
        }

        return mutable
    }

    private static func sentinelContent() -> NSAttributedString {
        let sentinel = NSMutableAttributedString(string: emptyContentSentinel)
        sentinel.addAttribute(.richMarkdownSentinel, value: true, range: NSRange(location: 0, length: sentinel.length))
        return sentinel
    }

    private static func serializeInlineContent(_ content: NSAttributedString) -> String {
        guard content.length > 0 else { return "" }

        var markdown = ""
        content.enumerateAttribute(.richMarkdownInlineStyle, in: NSRange(location: 0, length: content.length)) { value, range, _ in
            let inlineStyle = inlineStyle(from: value)
            let text = (content.string as NSString).substring(with: range)
            markdown += wrap(text: text, with: inlineStyle)
        }
        return markdown
    }

    private static func parseInlineContent(_ markdown: String) -> NSAttributedString {
        guard !markdown.isEmpty else { return NSAttributedString(string: "") }

        let mutable = NSMutableAttributedString()
        let nsString = markdown as NSString
        var index = 0

        while index < nsString.length {
            if let match = inlineMatch(in: markdown, from: index, marker: "***", style: [.bold, .italic]) {
                mutable.append(applyingInlineStyle(.bold.union(.italic), to: parseInlineContent(match.innerText)))
                index = match.nextLocation
                continue
            }

            if let match = inlineMatch(in: markdown, from: index, marker: "**", style: .bold) {
                mutable.append(applyingInlineStyle(.bold, to: parseInlineContent(match.innerText)))
                index = match.nextLocation
                continue
            }

            if let match = inlineMatch(in: markdown, from: index, marker: "`", style: .inlineCode) {
                let piece = NSMutableAttributedString(string: match.innerText)
                if piece.length > 0 {
                    piece.addAttribute(.richMarkdownInlineStyle, value: RichMarkdownInlineStyle.inlineCode.rawValue, range: NSRange(location: 0, length: piece.length))
                }
                mutable.append(piece)
                index = match.nextLocation
                continue
            }

            if let match = inlineMatch(in: markdown, from: index, marker: "*", style: .italic) {
                mutable.append(applyingInlineStyle(.italic, to: parseInlineContent(match.innerText)))
                index = match.nextLocation
                continue
            }

            let characterRange = nsString.rangeOfComposedCharacterSequence(at: index)
            mutable.append(NSAttributedString(string: nsString.substring(with: characterRange)))
            index = NSMaxRange(characterRange)
        }

        return mutable
    }

    private static func applyingInlineStyle(
        _ style: RichMarkdownInlineStyle,
        to content: NSAttributedString
    ) -> NSAttributedString {
        let mutable = NSMutableAttributedString(attributedString: content)
        let range = NSRange(location: 0, length: mutable.length)

        mutable.enumerateAttribute(.richMarkdownInlineStyle, in: range) { value, subrange, _ in
            var current = inlineStyle(from: value)
            if style == .inlineCode {
                current = [.inlineCode]
            } else {
                current.remove(.inlineCode)
                current.formUnion(style)
            }

            if current.isEmpty {
                mutable.removeAttribute(.richMarkdownInlineStyle, range: subrange)
            } else {
                mutable.addAttribute(.richMarkdownInlineStyle, value: current.rawValue, range: subrange)
            }
        }

        return mutable
    }

    private static func inlineMatch(
        in markdown: String,
        from location: Int,
        marker: String,
        style: RichMarkdownInlineStyle
    ) -> (innerText: String, nextLocation: Int)? {
        let nsString = markdown as NSString
        guard location + marker.count <= nsString.length else { return nil }
        guard nsString.substring(with: NSRange(location: location, length: marker.count)) == marker else {
            return nil
        }

        let searchStart = location + marker.count
        let searchRange = NSRange(location: searchStart, length: nsString.length - searchStart)
        let closingRange = nsString.range(of: marker, options: [], range: searchRange)

        guard closingRange.location != NSNotFound else { return nil }

        let innerRange = NSRange(location: searchStart, length: closingRange.location - searchStart)
        let innerText = nsString.substring(with: innerRange)
        return (innerText, closingRange.location + marker.count)
    }

    private static func wrap(text: String, with inlineStyle: RichMarkdownInlineStyle) -> String {
        guard !text.isEmpty else { return text }

        if inlineStyle.contains(.inlineCode) {
            return "`\(text)`"
        }

        if inlineStyle.contains(.bold), inlineStyle.contains(.italic) {
            return "***\(text)***"
        }

        if inlineStyle.contains(.bold) {
            return "**\(text)**"
        }

        if inlineStyle.contains(.italic) {
            return "*\(text)*"
        }

        return text
    }

    private static func lineContexts(
        in nsString: NSString,
        intersecting selectedRange: NSRange
    ) -> [RichMarkdownLineContext] {
        guard nsString.length > 0 else {
            return [
                RichMarkdownLineContext(
                    fullRange: NSRange(location: 0, length: 0),
                    contentRange: NSRange(location: 0, length: 0),
                    hasTrailingNewline: false
                )
            ]
        }

        let safeSelection = clamp(selection: selectedRange, to: nsString.length)
        let anchorLocation = min(safeSelection.location, max(nsString.length - 1, 0))
        let endLocation = min(max(NSMaxRange(safeSelection) - (safeSelection.length == 0 ? 0 : 1), 0), max(nsString.length - 1, 0))
        let first = nsString.lineRange(for: NSRange(location: anchorLocation, length: 0))
        let last = nsString.lineRange(for: NSRange(location: endLocation, length: 0))
        let totalRange = NSUnionRange(first, last)

        var contexts: [RichMarkdownLineContext] = []
        var cursor = totalRange.location

        while cursor < NSMaxRange(totalRange) {
            let fullRange = nsString.lineRange(for: NSRange(location: cursor, length: 0))
            let hasTrailingNewline = fullRange.length > 0
                && nsString.substring(with: NSRange(location: NSMaxRange(fullRange) - 1, length: 1)) == "\n"
            let contentRange = hasTrailingNewline
                ? NSRange(location: fullRange.location, length: fullRange.length - 1)
                : fullRange
            contexts.append(
                RichMarkdownLineContext(
                    fullRange: fullRange,
                    contentRange: contentRange,
                    hasTrailingNewline: hasTrailingNewline
                )
            )
            cursor = NSMaxRange(fullRange)
        }

        if contexts.isEmpty {
            contexts.append(
                RichMarkdownLineContext(
                    fullRange: NSRange(location: 0, length: nsString.length),
                    contentRange: NSRange(location: 0, length: nsString.length),
                    hasTrailingNewline: false
                )
            )
        }

        return contexts
    }

    private static func currentLineContext(
        in nsString: NSString,
        selection: NSRange
    ) -> RichMarkdownLineContext {
        lineContexts(in: nsString, intersecting: selection).first
            ?? RichMarkdownLineContext(
                fullRange: NSRange(location: 0, length: nsString.length),
                contentRange: NSRange(location: 0, length: nsString.length),
                hasTrailingNewline: false
            )
    }

    private static func contentRange(
        in attributedLine: NSAttributedString,
        for kind: RichMarkdownLineKind
    ) -> NSRange {
        let string = attributedLine.string
        let prefixLength = activePrefixLength(in: string, for: kind)
        return NSRange(
            location: min(prefixLength, (string as NSString).length),
            length: max((string as NSString).length - prefixLength, 0)
        )
    }

    private static func activePrefixLength(in string: String, for kind: RichMarkdownLineKind) -> Int {
        let nsString = string as NSString

        switch kind {
        case .unorderedList:
            return string.hasPrefix("• ") ? 2 : 0
        case .taskList:
            return (string.hasPrefix("☐ ") || string.hasPrefix("☑ ")) ? 2 : 0
        case .orderedList:
            let range = nsString.range(of: #"^\d+\. "#, options: .regularExpression)
            return range.location == 0 ? range.length : 0
        default:
            return 0
        }
    }

    private static func blockKind(from attributedLine: NSAttributedString) -> RichMarkdownLineKind? {
        guard attributedLine.length > 0 else { return nil }
        let attributes = attributedLine.attributes(at: 0, effectiveRange: nil)
        guard let rawValue = attributes[.richMarkdownBlockKind] as? String else { return nil }

        switch rawValue {
        case RichMarkdownStoredBlockKind.paragraph.rawValue:
            return .paragraph
        case RichMarkdownStoredBlockKind.heading.rawValue:
            let level = (attributes[.richMarkdownHeadingLevel] as? NSNumber)?.intValue ?? 1
            return .heading(level: max(1, min(level, 6)))
        case RichMarkdownStoredBlockKind.quote.rawValue:
            return .quote
        case RichMarkdownStoredBlockKind.unorderedList.rawValue:
            return .unorderedList
        case RichMarkdownStoredBlockKind.orderedList.rawValue:
            let number = (attributes[.richMarkdownListNumber] as? NSNumber)?.intValue ?? 1
            return .orderedList(number: max(number, 1))
        case RichMarkdownStoredBlockKind.taskList.rawValue:
            let isCompleted = (attributes[.richMarkdownTaskCompleted] as? NSNumber)?.boolValue ?? false
            return .taskList(isCompleted: isCompleted)
        case RichMarkdownStoredBlockKind.codeBlock.rawValue:
            return .codeBlock(language: attributes[.richMarkdownCodeLanguage] as? String)
        case RichMarkdownStoredBlockKind.tagLine.rawValue:
            return .tagLine
        default:
            return nil
        }
    }

    private static func semanticAttributes(for kind: RichMarkdownLineKind) -> [NSAttributedString.Key: Any] {
        var attributes: [NSAttributedString.Key: Any] = [:]

        switch kind {
        case .blank:
            return attributes
        case .paragraph:
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.paragraph.rawValue
        case let .heading(level):
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.heading.rawValue
            attributes[.richMarkdownHeadingLevel] = level
        case .quote:
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.quote.rawValue
        case .unorderedList:
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.unorderedList.rawValue
        case let .orderedList(number):
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.orderedList.rawValue
            attributes[.richMarkdownListNumber] = number
        case let .taskList(isCompleted):
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.taskList.rawValue
            attributes[.richMarkdownTaskCompleted] = isCompleted
        case let .codeBlock(language):
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.codeBlock.rawValue
            if let language, !language.isEmpty {
                attributes[.richMarkdownCodeLanguage] = language
            }
        case .tagLine:
            attributes[.richMarkdownBlockKind] = RichMarkdownStoredBlockKind.tagLine.rawValue
        }

        return attributes
    }

    private static func blockAttributes(for kind: RichMarkdownLineKind) -> [NSAttributedString.Key: Any] {
        [
            .paragraphStyle: paragraphStyle(for: kind),
            .foregroundColor: baseForegroundColor(for: kind),
            .font: font(for: kind, inlineStyle: [])
        ]
    }

    private static func baseContentAttributes(for kind: RichMarkdownLineKind) -> [NSAttributedString.Key: Any] {
        [
            .paragraphStyle: paragraphStyle(for: kind),
            .foregroundColor: baseForegroundColor(for: kind),
            .font: font(for: kind, inlineStyle: [])
        ]
    }

    private static func contentAttributes(
        for kind: RichMarkdownLineKind,
        inlineStyle: RichMarkdownInlineStyle
    ) -> [NSAttributedString.Key: Any] {
        var attributes: [NSAttributedString.Key: Any] = [
            .foregroundColor: baseForegroundColor(for: kind),
            .font: font(for: kind, inlineStyle: inlineStyle)
        ]

        if inlineStyle.contains(.inlineCode) {
            attributes[.backgroundColor] = WeimoTheme.NSColors.accent.withAlphaComponent(0.96)
        } else if case .codeBlock = kind {
            attributes[.backgroundColor] = WeimoTheme.NSColors.panelSoft.withAlphaComponent(0.92)
        }

        return attributes
    }

    private static func prefixAttributes(for kind: RichMarkdownLineKind) -> [NSAttributedString.Key: Any] {
        [
            .foregroundColor: prefixForegroundColor(for: kind),
            .font: font(for: kind, inlineStyle: [])
        ]
    }

    private static func paragraphStyle(for kind: RichMarkdownLineKind) -> NSParagraphStyle {
        let style = NSMutableParagraphStyle()
        style.lineSpacing = MarkdownCardStyleTokens.editorLineSpacing

        switch kind {
        case .heading:
            style.paragraphSpacing = MarkdownCardStyleTokens.editorHeadingParagraphSpacing
        case .quote:
            style.headIndent = MarkdownCardStyleTokens.editorQuoteIndent
            style.firstLineHeadIndent = MarkdownCardStyleTokens.editorQuoteIndent
            style.paragraphSpacing = MarkdownCardStyleTokens.editorQuoteParagraphSpacing
        case .unorderedList, .orderedList, .taskList:
            style.paragraphSpacing = MarkdownCardStyleTokens.editorListParagraphSpacing
        case .codeBlock:
            style.paragraphSpacing = MarkdownCardStyleTokens.editorCodeParagraphSpacing
            style.headIndent = MarkdownCardStyleTokens.editorCodeIndent
            style.firstLineHeadIndent = MarkdownCardStyleTokens.editorCodeIndent
        default:
            style.paragraphSpacing = MarkdownCardStyleTokens.editorParagraphSpacing
        }

        return style
    }

    private static func font(
        for kind: RichMarkdownLineKind,
        inlineStyle: RichMarkdownInlineStyle
    ) -> NSFont {
        let baseFont: NSFont

        switch kind {
        case let .heading(level):
            baseFont = semanticFont(
                from: MarkdownCardStyleTokens.headingTypography(for: level)
            )
        case .codeBlock:
            let bodyFont = semanticFont(
                from: MarkdownHeadingTypographyToken(textStyle: .body, weight: .regular)
            )
            baseFont = .monospacedSystemFont(ofSize: bodyFont.pointSize, weight: .regular)
        default:
            baseFont = semanticFont(
                from: MarkdownHeadingTypographyToken(textStyle: .body, weight: .regular)
            )
        }

        if inlineStyle.contains(.inlineCode) {
            return .monospacedSystemFont(ofSize: baseFont.pointSize, weight: .regular)
        }

        var font = baseFont
        let manager = NSFontManager.shared

        if inlineStyle.contains(.bold) {
            font = manager.convert(font, toHaveTrait: .boldFontMask)
        }

        if inlineStyle.contains(.italic) {
            font = manager.convert(font, toHaveTrait: .italicFontMask)
        }

        return font
    }

    private static func baseForegroundColor(for kind: RichMarkdownLineKind) -> NSColor {
        switch kind {
        case .quote:
            return WeimoTheme.NSColors.mutedForeground
        case .tagLine:
            return WeimoTheme.NSColors.primary
        default:
            return WeimoTheme.NSColors.foreground
        }
    }

    private static func prefixForegroundColor(for kind: RichMarkdownLineKind) -> NSColor {
        switch kind {
        case .taskList:
            return WeimoTheme.NSColors.mutedForeground
        case .unorderedList, .orderedList:
            return WeimoTheme.NSColors.mutedForeground
        default:
            return baseForegroundColor(for: kind)
        }
    }

    private static func semanticFont(from token: MarkdownHeadingTypographyToken) -> NSFont {
        let baseFont: NSFont
        switch token.textStyle {
        case .title3:
            baseFont = .preferredFont(forTextStyle: .title3)
        case .headline:
            baseFont = .preferredFont(forTextStyle: .headline)
        case .body:
            baseFont = .preferredFont(forTextStyle: .body)
        }

        let manager = NSFontManager.shared
        switch token.weight {
        case .regular:
            return manager.convert(baseFont, toNotHaveTrait: .boldFontMask)
        case .semibold:
            return NSFont.systemFont(ofSize: baseFont.pointSize, weight: .semibold)
        case .bold:
            return NSFont.systemFont(ofSize: baseFont.pointSize, weight: .bold)
        }
    }

    private static func displayPrefix(for kind: RichMarkdownLineKind) -> String {
        switch kind {
        case .unorderedList:
            return "• "
        case let .orderedList(number):
            return "\(number). "
        case let .taskList(isCompleted):
            return isCompleted ? "☑ " : "☐ "
        default:
            return ""
        }
    }

    private static func displayPrefixLength(for kind: RichMarkdownLineKind) -> Int {
        (displayPrefix(for: kind) as NSString).length
    }

    private static func needsSentinel(for kind: RichMarkdownLineKind) -> Bool {
        switch kind {
        case .heading, .quote, .codeBlock:
            return true
        default:
            return false
        }
    }

    private static func parseHeading(_ line: String) -> (level: Int, content: String)? {
        let nsString = line as NSString
        let range = nsString.range(of: #"^(#{1,6})\s?(.*)$"#, options: .regularExpression)
        guard range.location == 0 else { return nil }

        let hashes = nsString.substring(with: nsString.range(of: #"^(#{1,6})"#, options: .regularExpression))
        let level = min(hashes.count, 6)
        let contentStart = level
        let content = line.count > contentStart
            ? String(line.dropFirst(contentStart)).trimmingCharacters(in: .whitespaces)
            : ""
        return (level, content)
    }

    private static func parseQuote(_ line: String) -> String? {
        guard line.hasPrefix(">") else { return nil }
        return String(line.dropFirst()).trimmingCharacters(in: .whitespaces)
    }

    private static func parseUnorderedList(_ line: String) -> String? {
        let nsString = line as NSString
        let range = nsString.range(of: #"^[-*+]\s(.*)$"#, options: .regularExpression)
        guard range.location == 0 else { return nil }
        return line.count > 2 ? String(line.dropFirst(2)) : ""
    }

    private static func parseOrderedList(_ line: String) -> (number: Int, content: String)? {
        let nsString = line as NSString
        let prefixRange = nsString.range(of: #"^\d+\.\s"#, options: .regularExpression)
        guard prefixRange.location == 0 else { return nil }
        let prefix = nsString.substring(with: prefixRange)
        let numberString = prefix.replacingOccurrences(of: ". ", with: "")
        guard let number = Int(numberString) else { return nil }
        let content = String(line.dropFirst(prefix.count))
        return (number, content)
    }

    private static func parseTaskList(_ line: String) -> (isCompleted: Bool, content: String)? {
        let nsString = line as NSString
        let range = nsString.range(of: #"^[-*]\s\[( |x|X)\]\s?"#, options: .regularExpression)
        guard range.location == 0 else { return nil }
        let prefix = nsString.substring(with: range)
        let isCompleted = prefix.contains("[x]") || prefix.contains("[X]")
        let content = String(line.dropFirst(prefix.count))
        return (isCompleted, content)
    }

    private static func isTagLine(_ line: String) -> Bool {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        let tokens = trimmed.split(whereSeparator: \.isWhitespace)
        guard !tokens.isEmpty else { return false }

        return tokens.allSatisfy { token in
            guard token.count > 1, token.first == "#" else { return false }
            return token.dropFirst().first != "#"
        }
    }

    private static func inlineStyle(from value: Any?) -> RichMarkdownInlineStyle {
        if let rawValue = value as? NSNumber {
            return RichMarkdownInlineStyle(rawValue: rawValue.intValue)
        }

        if let attributes = value as? [NSAttributedString.Key: Any] {
            if let rawValue = attributes[.richMarkdownInlineStyle] as? NSNumber {
                return RichMarkdownInlineStyle(rawValue: rawValue.intValue)
            }
        }

        return []
    }

    private static func clamp(selection: NSRange, to length: Int) -> NSRange {
        let location = min(max(selection.location, 0), length)
        let maxLength = max(length - location, 0)
        let clampedLength = min(max(selection.length, 0), maxLength)
        return NSRange(location: location, length: clampedLength)
    }
}

private struct RichMarkdownLine {
    let kind: RichMarkdownLineKind
    let content: NSAttributedString
}

private enum RichMarkdownLineKind: Equatable {
    case blank
    case paragraph
    case heading(level: Int)
    case quote
    case unorderedList
    case orderedList(number: Int)
    case taskList(isCompleted: Bool)
    case codeBlock(language: String?)
    case tagLine
}

private enum RichMarkdownBlockTransform {
    case heading(level: Int)
    case quote
    case unorderedList
    case taskList(isCompleted: Bool)
    case codeBlock(language: String?)
}

private enum RichMarkdownStoredBlockKind: String {
    case paragraph
    case heading
    case quote
    case unorderedList
    case orderedList
    case taskList
    case codeBlock
    case tagLine
}

private struct RichMarkdownLineContext {
    let fullRange: NSRange
    let contentRange: NSRange
    let hasTrailingNewline: Bool
}

struct RichMarkdownInlineStyle: OptionSet, Equatable {
    let rawValue: Int

    static let bold = RichMarkdownInlineStyle(rawValue: 1 << 0)
    static let italic = RichMarkdownInlineStyle(rawValue: 1 << 1)
    static let inlineCode = RichMarkdownInlineStyle(rawValue: 1 << 2)
}

extension NSAttributedString.Key {
    static let richMarkdownBlockKind = NSAttributedString.Key("weimo.richMarkdown.blockKind")
    static let richMarkdownHeadingLevel = NSAttributedString.Key("weimo.richMarkdown.headingLevel")
    static let richMarkdownListNumber = NSAttributedString.Key("weimo.richMarkdown.listNumber")
    static let richMarkdownTaskCompleted = NSAttributedString.Key("weimo.richMarkdown.taskCompleted")
    static let richMarkdownCodeLanguage = NSAttributedString.Key("weimo.richMarkdown.codeLanguage")
    static let richMarkdownInlineStyle = NSAttributedString.Key("weimo.richMarkdown.inlineStyle")
    static let richMarkdownSentinel = NSAttributedString.Key("weimo.richMarkdown.sentinel")
}
