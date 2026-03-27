import Foundation

struct MarkdownEditorStats: Equatable {
    let wordCount: Int
    let characterCount: Int
    let tags: [String]

    var tagCount: Int { tags.count }
}

enum MarkdownEditAction: String, CaseIterable, Hashable {
    case heading
    case bold
    case italic
    case inlineCode
    case quote
    case bulletList
    case taskList
    case codeBlock
}

struct MarkdownEditResult: Equatable {
    let text: String
    let selectedRange: NSRange
}

struct MarkdownOrderedListItem: Equatable {
    let number: Int
    let text: String
}

struct MarkdownTaskListItem: Equatable {
    let isCompleted: Bool
    let text: String
}

enum MarkdownBlock: Equatable {
    case heading(level: Int, text: String)
    case tagLine(tags: [String])
    case paragraph(text: String)
    case unorderedList(items: [String])
    case orderedList(items: [MarkdownOrderedListItem])
    case taskList(items: [MarkdownTaskListItem])
    case blockquote(text: String)
    case codeBlock(language: String?, code: String)
    case table(headers: [String], rows: [[String]])
    case thematicBreak
}

enum MemoContent {
    static func appendTags(content: String, tags: [String]) -> String {
        let normalizedContent = content.trimmingCharacters(in: .whitespacesAndNewlines)
        let suffix = tags.map { "#\($0)" }.joined(separator: " ")

        guard !suffix.isEmpty else { return normalizedContent }
        guard !normalizedContent.isEmpty else { return suffix }
        return "\(normalizedContent)\n\n\(suffix)"
    }

    static func parseEditorContent(_ input: String) -> MemoPayload {
        let trimmed = input.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmed.isEmpty else {
            return MemoPayload(content: "", tags: ["无"])
        }

        var lines = trimmed.components(separatedBy: .newlines)
        let lastLine = lines.last ?? ""
        let regex = try? NSRegularExpression(pattern: "#(\\S+)")
        let range = NSRange(lastLine.startIndex..<lastLine.endIndex, in: lastLine)
        let tags = regex?.matches(in: lastLine, range: range).compactMap { match -> String? in
            guard let captureRange = Range(match.range(at: 1), in: lastLine) else { return nil }
            return String(lastLine[captureRange])
        } ?? []

        if !tags.isEmpty {
            lines.removeLast()
            return MemoPayload(
                content: lines.joined(separator: "\n").trimmingCharacters(in: .whitespacesAndNewlines),
                tags: tags
            )
        }

        return MemoPayload(content: trimmed, tags: ["无"])
    }

    static func updatePayload(from input: String) -> MemoUpdatePayload {
        let payload = parseEditorContent(input)
        return MemoUpdatePayload(content: payload.content, tags: payload.tags)
    }

    static func editorStats(for markdown: String) -> MarkdownEditorStats {
        let trimmed = markdown.trimmingCharacters(in: .whitespacesAndNewlines)
        let payload = parseEditorContent(markdown)
        let content = payload.content
        let wordCount = content.split(whereSeparator: \.isWhitespace).count

        return MarkdownEditorStats(
            wordCount: wordCount,
            characterCount: trimmed.count,
            tags: payload.tags.filter { !$0.isEmpty && $0 != "无" }
        )
    }

    static func applyEditAction(
        _ action: MarkdownEditAction,
        to text: String,
        selectedRange: NSRange?
    ) -> MarkdownEditResult {
        switch action {
        case .heading:
            return prefixSelectedLines(
                in: text,
                selectedRange: selectedRange,
                prefix: "# ",
                placeholder: "标题"
            )
        case .bold:
            return wrapSelection(
                in: text,
                selectedRange: selectedRange,
                prefix: "**",
                suffix: "**",
                placeholder: "加粗内容"
            )
        case .italic:
            return wrapSelection(
                in: text,
                selectedRange: selectedRange,
                prefix: "*",
                suffix: "*",
                placeholder: "强调内容"
            )
        case .inlineCode:
            return wrapSelection(
                in: text,
                selectedRange: selectedRange,
                prefix: "`",
                suffix: "`",
                placeholder: "code"
            )
        case .quote:
            return prefixSelectedLines(
                in: text,
                selectedRange: selectedRange,
                prefix: "> ",
                placeholder: "引用"
            )
        case .bulletList:
            return prefixSelectedLines(
                in: text,
                selectedRange: selectedRange,
                prefix: "- ",
                placeholder: "列表项"
            )
        case .taskList:
            return prefixSelectedLines(
                in: text,
                selectedRange: selectedRange,
                prefix: "- [ ] ",
                placeholder: "待办"
            )
        case .codeBlock:
            return fencedCodeBlock(in: text, selectedRange: selectedRange, placeholder: "code")
        }
    }

    static func blocks(for markdown: String) -> [MarkdownBlock] {
        let normalized = markdown.replacingOccurrences(of: "\r\n", with: "\n")
        let lines = normalized.components(separatedBy: "\n")
        var blocks: [MarkdownBlock] = []
        var index = 0

        while index < lines.count {
            let line = lines[index]

            if line.trimmingCharacters(in: .whitespaces).isEmpty {
                index += 1
                continue
            }

            if let codeBlock = parseCodeBlock(lines: lines, startIndex: index) {
                blocks.append(codeBlock.block)
                index = codeBlock.nextIndex
                continue
            }

            if isThematicBreak(line) {
                blocks.append(.thematicBreak)
                index += 1
                continue
            }

            if let heading = parseHeading(line) {
                blocks.append(.heading(level: heading.level, text: heading.text))
                index += 1
                continue
            }

            if let tags = parseTagLine(line) {
                blocks.append(.tagLine(tags: tags))
                index += 1
                continue
            }

            if let table = parseTable(lines: lines, startIndex: index) {
                blocks.append(table.block)
                index = table.nextIndex
                continue
            }

            if let taskList = parseTaskList(lines: lines, startIndex: index) {
                blocks.append(taskList.block)
                index = taskList.nextIndex
                continue
            }

            if let orderedList = parseOrderedList(lines: lines, startIndex: index) {
                blocks.append(orderedList.block)
                index = orderedList.nextIndex
                continue
            }

            if let unorderedList = parseUnorderedList(lines: lines, startIndex: index) {
                blocks.append(unorderedList.block)
                index = unorderedList.nextIndex
                continue
            }

            if let quote = parseBlockquote(lines: lines, startIndex: index) {
                blocks.append(quote.block)
                index = quote.nextIndex
                continue
            }

            let paragraph = parseParagraph(lines: lines, startIndex: index)
            blocks.append(paragraph.block)
            index = paragraph.nextIndex
        }

        return blocks
    }

    static func inlineAttributedString(for markdown: String) -> AttributedString {
        let options = AttributedString.MarkdownParsingOptions(
            interpretedSyntax: .inlineOnlyPreservingWhitespace,
            failurePolicy: .returnPartiallyParsedIfPossible
        )

        return (try? AttributedString(markdown: markdown, options: options))
            ?? AttributedString(markdown)
    }

    static func previewAttributedString(for markdown: String) -> AttributedString {
        let options = AttributedString.MarkdownParsingOptions(
            interpretedSyntax: .full,
            failurePolicy: .returnPartiallyParsedIfPossible
        )
        return (try? AttributedString(markdown: markdown, options: options))
            ?? AttributedString(markdown)
    }

    private static func wrapSelection(
        in text: String,
        selectedRange: NSRange?,
        prefix: String,
        suffix: String,
        placeholder: String
    ) -> MarkdownEditResult {
        let nsText = text as NSString
        let range = normalizedSelectionRange(selectedRange, textLength: nsText.length)
        let selectedText = nsText.substring(with: range)
        let content = selectedText.isEmpty ? placeholder : selectedText
        let inserted = prefix + content + suffix
        let newText = nsText.replacingCharacters(in: range, with: inserted)
        let selectedLocation = range.location + (prefix as NSString).length
        let selectedLength = (content as NSString).length

        return MarkdownEditResult(
            text: newText,
            selectedRange: NSRange(location: selectedLocation, length: selectedLength)
        )
    }

    private static func prefixSelectedLines(
        in text: String,
        selectedRange: NSRange?,
        prefix: String,
        placeholder: String
    ) -> MarkdownEditResult {
        let nsText = text as NSString
        let range = normalizedSelectionRange(selectedRange, textLength: nsText.length)

        guard range.length > 0 else {
            let inserted = prefix + placeholder
            let newText = nsText.replacingCharacters(in: range, with: inserted)

            return MarkdownEditResult(
                text: newText,
                selectedRange: NSRange(
                    location: range.location + (prefix as NSString).length,
                    length: (placeholder as NSString).length
                )
            )
        }

        let selectedText = nsText.substring(with: range)
        let prefixed = selectedText
            .components(separatedBy: "\n")
            .map { prefix + $0 }
            .joined(separator: "\n")
        let newText = nsText.replacingCharacters(in: range, with: prefixed)

        return MarkdownEditResult(
            text: newText,
            selectedRange: NSRange(location: range.location, length: (prefixed as NSString).length)
        )
    }

    private static func fencedCodeBlock(
        in text: String,
        selectedRange: NSRange?,
        placeholder: String
    ) -> MarkdownEditResult {
        let nsText = text as NSString
        let range = normalizedSelectionRange(selectedRange, textLength: nsText.length)
        let selectedText = nsText.substring(with: range)
        let content = selectedText.isEmpty ? placeholder : selectedText
        let inserted = "```\n\(content)\n```"
        let newText = nsText.replacingCharacters(in: range, with: inserted)
        let selectedLocation = range.location + ("```\n" as NSString).length

        return MarkdownEditResult(
            text: newText,
            selectedRange: NSRange(location: selectedLocation, length: (content as NSString).length)
        )
    }

    private static func normalizedSelectionRange(
        _ range: NSRange?,
        textLength: Int
    ) -> NSRange {
        guard let range else {
            return NSRange(location: textLength, length: 0)
        }

        let clampedLocation = min(max(range.location, 0), textLength)
        let maxLength = max(textLength - clampedLocation, 0)
        let clampedLength = min(max(range.length, 0), maxLength)
        return NSRange(location: clampedLocation, length: clampedLength)
    }

    private static func isThematicBreak(_ line: String) -> Bool {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        guard trimmed.count >= 3 else { return false }
        let compact = trimmed.replacingOccurrences(of: " ", with: "")
        guard let marker = compact.first, ["-", "_", "*"].contains(marker) else { return false }
        return compact.allSatisfy { $0 == marker } && compact.count >= 3
    }

    private static func parseHeading(_ line: String) -> (level: Int, text: String)? {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        guard trimmed.hasPrefix("#") else { return nil }

        let hashes = trimmed.prefix { $0 == "#" }
        let level = min(hashes.count, 6)
        let remainder = trimmed.dropFirst(level)
        guard remainder.first?.isWhitespace == true else { return nil }

        let text = remainder.trimmingCharacters(in: .whitespaces)
        guard !text.isEmpty else { return nil }
        return (level, text)
    }

    private static func parseTagLine(_ line: String) -> [String]? {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        let tokens = trimmed.split { $0.isWhitespace }
        guard !tokens.isEmpty else { return nil }

        let tags = tokens.compactMap(parseTagToken)
        guard tags.count == tokens.count else { return nil }
        return tags
    }

    private static func parseTagToken(_ token: Substring) -> String? {
        guard token.count > 1, token.first == "#" else { return nil }
        guard token.dropFirst().first != "#" else { return nil }
        return String(token.dropFirst())
    }

    private static func parseCodeBlock(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int)? {
        let opening = lines[startIndex].trimmingCharacters(in: .whitespaces)
        guard opening.hasPrefix("```") else { return nil }

        let languageToken = opening.dropFirst(3).trimmingCharacters(in: .whitespaces)
        let language = languageToken.isEmpty ? nil : languageToken
        var cursor = startIndex + 1
        var buffer: [String] = []

        while cursor < lines.count {
            if lines[cursor].trimmingCharacters(in: .whitespaces).hasPrefix("```") {
                return (
                    .codeBlock(language: language, code: buffer.joined(separator: "\n")),
                    cursor + 1
                )
            }

            buffer.append(lines[cursor])
            cursor += 1
        }

        return (
            .codeBlock(language: language, code: buffer.joined(separator: "\n")),
            cursor
        )
    }

    private static func parseTable(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int)? {
        guard startIndex + 1 < lines.count else { return nil }
        let headerLine = lines[startIndex]
        let separatorLine = lines[startIndex + 1]
        guard headerLine.contains("|"), isTableSeparator(separatorLine) else { return nil }

        let headers = splitTableRow(headerLine)
        guard !headers.isEmpty else { return nil }

        var rows: [[String]] = []
        var cursor = startIndex + 2

        while cursor < lines.count {
            let line = lines[cursor]
            let trimmed = line.trimmingCharacters(in: .whitespaces)
            guard !trimmed.isEmpty, line.contains("|") else { break }
            rows.append(splitTableRow(line))
            cursor += 1
        }

        return (.table(headers: headers, rows: rows), cursor)
    }

    private static func isTableSeparator(_ line: String) -> Bool {
        let columns = splitTableRow(line)
        guard !columns.isEmpty else { return false }

        return columns.allSatisfy { column in
            let trimmed = column.replacingOccurrences(of: " ", with: "")
            guard !trimmed.isEmpty else { return false }
            return trimmed.allSatisfy { $0 == "-" || $0 == ":" }
        }
    }

    private static func splitTableRow(_ line: String) -> [String] {
        var trimmed = line.trimmingCharacters(in: .whitespaces)

        if trimmed.hasPrefix("|") {
            trimmed.removeFirst()
        }
        if trimmed.hasSuffix("|") {
            trimmed.removeLast()
        }

        return trimmed
            .split(separator: "|", omittingEmptySubsequences: false)
            .map { $0.trimmingCharacters(in: .whitespaces) }
    }

    private static func parseTaskList(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int)? {
        var items: [MarkdownTaskListItem] = []
        var cursor = startIndex

        while cursor < lines.count, let item = parseTaskItem(lines[cursor]) {
            items.append(item)
            cursor += 1
        }

        guard !items.isEmpty else { return nil }
        return (.taskList(items: items), cursor)
    }

    private static func parseTaskItem(_ line: String) -> MarkdownTaskListItem? {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        guard trimmed.hasPrefix("- [") || trimmed.hasPrefix("* [") else { return nil }
        guard trimmed.count >= 6 else { return nil }

        let markerIndex = trimmed.index(trimmed.startIndex, offsetBy: 3)
        let marker = trimmed[markerIndex]
        let textStart = trimmed.index(trimmed.startIndex, offsetBy: 6)
        let text = String(trimmed[textStart...]).trimmingCharacters(in: .whitespaces)
        guard !text.isEmpty else { return nil }

        return MarkdownTaskListItem(
            isCompleted: marker == "x" || marker == "X",
            text: text
        )
    }

    private static func parseOrderedList(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int)? {
        var items: [MarkdownOrderedListItem] = []
        var cursor = startIndex

        while cursor < lines.count, let item = parseOrderedItem(lines[cursor]) {
            items.append(item)
            cursor += 1
        }

        guard !items.isEmpty else { return nil }
        return (.orderedList(items: items), cursor)
    }

    private static func parseOrderedItem(_ line: String) -> MarkdownOrderedListItem? {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        guard let dotIndex = trimmed.firstIndex(of: ".") else { return nil }
        let numberString = trimmed[..<dotIndex]
        guard let number = Int(numberString) else { return nil }

        let contentStart = trimmed.index(after: dotIndex)
        let remainder = trimmed[contentStart...].trimmingCharacters(in: .whitespaces)
        guard !remainder.isEmpty else { return nil }

        return MarkdownOrderedListItem(number: number, text: remainder)
    }

    private static func parseUnorderedList(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int)? {
        var items: [String] = []
        var cursor = startIndex

        while cursor < lines.count, let item = parseUnorderedItem(lines[cursor]) {
            items.append(item)
            cursor += 1
        }

        guard !items.isEmpty else { return nil }
        return (.unorderedList(items: items), cursor)
    }

    private static func parseUnorderedItem(_ line: String) -> String? {
        let trimmed = line.trimmingCharacters(in: .whitespaces)
        guard trimmed.hasPrefix("- ") || trimmed.hasPrefix("* ") || trimmed.hasPrefix("+ ") else {
            return nil
        }
        guard !trimmed.hasPrefix("- ["), !trimmed.hasPrefix("* [") else {
            return nil
        }

        let text = trimmed.dropFirst(2).trimmingCharacters(in: .whitespaces)
        return text.isEmpty ? nil : text
    }

    private static func parseBlockquote(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int)? {
        var parts: [String] = []
        var cursor = startIndex

        while cursor < lines.count {
            let trimmed = lines[cursor].trimmingCharacters(in: .whitespaces)
            guard trimmed.hasPrefix(">") else { break }

            let withoutMarker = trimmed.dropFirst().trimmingCharacters(in: .whitespaces)
            parts.append(withoutMarker)
            cursor += 1
        }

        guard !parts.isEmpty else { return nil }
        return (.blockquote(text: parts.joined(separator: "\n")), cursor)
    }

    private static func parseParagraph(
        lines: [String],
        startIndex: Int
    ) -> (block: MarkdownBlock, nextIndex: Int) {
        var parts: [String] = []
        var cursor = startIndex

        while cursor < lines.count {
            let line = lines[cursor]
            if line.trimmingCharacters(in: .whitespaces).isEmpty {
                break
            }

            if cursor != startIndex, isBlockStarter(lines: lines, index: cursor) {
                break
            }

            parts.append(line)
            cursor += 1
        }

        return (.paragraph(text: parts.joined(separator: "\n")), cursor)
    }

    private static func isBlockStarter(lines: [String], index: Int) -> Bool {
        let line = lines[index]
        if isThematicBreak(line) { return true }
        if parseHeading(line) != nil { return true }
        if parseTagLine(line) != nil { return true }
        if parseTaskItem(line) != nil { return true }
        if parseOrderedItem(line) != nil { return true }
        if parseUnorderedItem(line) != nil { return true }
        if line.trimmingCharacters(in: .whitespaces).hasPrefix(">") { return true }
        if line.trimmingCharacters(in: .whitespaces).hasPrefix("```") { return true }
        if parseTable(lines: lines, startIndex: index) != nil { return true }
        return false
    }
}
