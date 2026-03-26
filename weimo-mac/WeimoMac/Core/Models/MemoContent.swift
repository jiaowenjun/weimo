import Foundation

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

    static func previewAttributedString(for markdown: String) -> AttributedString {
        let options = AttributedString.MarkdownParsingOptions(
            interpretedSyntax: .full,
            failurePolicy: .returnPartiallyParsedIfPossible
        )
        return (try? AttributedString(markdown: markdown, options: options))
            ?? AttributedString(markdown)
    }
}
