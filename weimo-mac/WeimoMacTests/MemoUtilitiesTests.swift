import XCTest
@testable import WeimoMac

final class MemoUtilitiesTests: XCTestCase {
    func testMemoDateArrayMappingAndSortingHelpers() {
        let dto = MemoDTO(
            id: 1,
            createdAtUTC: [2026, 84, 10, 30, 0, 0, 0, 0, 0],
            updatedAtUTC: [2026, 84, 11, 15, 0, 0, 0, 0, 0],
            tags: ["学习/SwiftUI"],
            content: "hello"
        )

        let memo = dto.memo
        XCTAssertEqual(memo.id, 1)
        XCTAssertEqual(memo.tags, ["学习/SwiftUI"])
        XCTAssertFalse(memo.createdAt == .distantPast)
    }

    func testMemoEditorParsingRoundTrip() {
        let input = """
        今天继续完善 Mac 客户端。

        #项目/weimo #学习/SwiftUI
        """

        let payload = MemoContent.parseEditorContent(input)
        XCTAssertEqual(payload.content, "今天继续完善 Mac 客户端。")
        XCTAssertEqual(payload.tags, ["项目/weimo", "学习/SwiftUI"])

        let appended = MemoContent.appendTags(content: payload.content, tags: payload.tags)
        XCTAssertTrue(appended.contains("#项目/weimo"))
        XCTAssertTrue(appended.contains("#学习/SwiftUI"))
    }

    func testMemoEditorDefaultsToWuTag() {
        let payload = MemoContent.parseEditorContent("纯文本内容")
        XCTAssertEqual(payload.tags, ["无"])
    }

    func testMarkdownEditWrapsSelection() {
        let source = "hello world"
        let result = MemoContent.applyEditAction(
            .bold,
            to: source,
            selectedRange: NSRange(location: 0, length: 5)
        )

        XCTAssertEqual(result.text, "**hello** world")
    }

    func testMarkdownEditPrefixesSelectedLines() {
        let source = "first\nsecond"
        let result = MemoContent.applyEditAction(
            .taskList,
            to: source,
            selectedRange: NSRange(location: 0, length: (source as NSString).length)
        )

        XCTAssertEqual(result.text, "- [ ] first\n- [ ] second")
    }

    func testMarkdownHeadingRequiresSpaceAfterHash() {
        let blocks = MemoContent.blocks(for: """
        # 标题
        ## 二级标题
        #标签/路径
        """)

        XCTAssertEqual(blocks[0], .heading(level: 1, text: "标题"))
        XCTAssertEqual(blocks[1], .heading(level: 2, text: "二级标题"))
        XCTAssertEqual(blocks[2], .tagLine(tags: ["标签/路径"]))
    }

    func testMarkdownTagLineOnlyMatchesStandaloneTagRows() {
        let paragraphBlocks = MemoContent.blocks(for: "正文里的 #tag")
        XCTAssertEqual(paragraphBlocks, [.paragraph(text: "正文里的 #tag")])

        let listBlocks = MemoContent.blocks(for: "- #tag")
        XCTAssertEqual(listBlocks, [.unorderedList(items: ["#tag"])])

        let tagLineBlocks = MemoContent.blocks(for: "#项目/weimo #学习/SwiftUI")
        XCTAssertEqual(tagLineBlocks, [.tagLine(tags: ["项目/weimo", "学习/SwiftUI"])])
    }

    func testMarkdownParserBuildsMajorBlocks() {
        let markdown = """
        # 标题

        一段普通文本。

        #项目/weimo #学习/SwiftUI

        - 列表项
        - 第二项

        - [x] 已完成
        - [ ] 待处理

        > 引用内容

        ```swift
        print("hi")
        ```

        | 列1 | 列2 |
        | --- | --- |
        | A | B |
        """

        let blocks = MemoContent.blocks(for: markdown)

        XCTAssertEqual(blocks[0], .heading(level: 1, text: "标题"))
        XCTAssertEqual(blocks[1], .paragraph(text: "一段普通文本。"))
        XCTAssertEqual(blocks[2], .tagLine(tags: ["项目/weimo", "学习/SwiftUI"]))
        XCTAssertEqual(blocks[3], .unorderedList(items: ["列表项", "第二项"]))
        XCTAssertEqual(
            blocks[4],
            .taskList(
                items: [
                    MarkdownTaskListItem(isCompleted: true, text: "已完成"),
                    MarkdownTaskListItem(isCompleted: false, text: "待处理"),
                ]
            )
        )
        XCTAssertEqual(blocks[5], .blockquote(text: "引用内容"))
        XCTAssertEqual(blocks[6], .codeBlock(language: "swift", code: "print(\"hi\")"))
        XCTAssertEqual(
            blocks[7],
            .table(headers: ["列1", "列2"], rows: [["A", "B"]])
        )
    }

    func testRichMarkdownDocumentRoundTripsSupportedBlocks() {
        let markdown = """
        # 标题

        **加粗** *斜体* `code`

        - 列表项
        1. 有序项
        - [x] 已完成
        > 引用内容

        ```swift
        print("hi")
        ```
        """

        let attributed = RichMarkdownDocument.makeAttributedString(from: markdown)

        XCTAssertEqual(RichMarkdownDocument.markdown(from: attributed), markdown)
    }

    func testRichMarkdownDocumentPreservesTagLineAndUnsupportedTable() {
        let markdown = """
        第一行
        #项目/weimo #学习/SwiftUI

        | 列1 | 列2 |
        | --- | --- |
        | A | B |
        """

        let attributed = RichMarkdownDocument.makeAttributedString(from: markdown)

        XCTAssertEqual(RichMarkdownDocument.markdown(from: attributed), markdown)
    }

    func testRichMarkdownNormalizesTypedMarkdownIntoStyledDocument() {
        let raw = NSAttributedString(string: "# 标题")
        let result = RichMarkdownDocument.normalizedEditingResult(
            in: raw,
            selectedRange: NSRange(location: raw.length, length: 0)
        )

        XCTAssertNotNil(result)
        XCTAssertEqual(
            RichMarkdownDocument.markdown(from: result?.attributedString ?? raw),
            "# 标题"
        )
    }

    func testRichMarkdownToolbarActionSerializesToCanonicalMarkdown() {
        let source = RichMarkdownDocument.makeAttributedString(from: "hello")
        let result = RichMarkdownDocument.editingResult(
            applying: .bold,
            to: source,
            selectedRange: NSRange(location: 0, length: 5)
        )

        XCTAssertEqual(RichMarkdownDocument.markdown(from: result.attributedString), "**hello**")
    }

    func testRichMarkdownInsertNewlineContinuesListAndDeleteRemovesStyle() {
        let source = RichMarkdownDocument.makeAttributedString(from: "- item")
        let continued = RichMarkdownDocument.insertNewlineResult(
            in: source,
            selectedRange: NSRange(location: source.length, length: 0)
        )

        XCTAssertEqual(
            RichMarkdownDocument.markdown(from: continued?.attributedString ?? source),
            "- item\n- "
        )

        let removed = RichMarkdownDocument.deleteBackwardResult(
            in: source,
            selectedRange: NSRange(location: 2, length: 0)
        )

        XCTAssertEqual(
            RichMarkdownDocument.markdown(from: removed?.attributedString ?? source),
            "item"
        )
    }

    func testRichMarkdownHeadingAndBodyTypographyAlignWithCardTokens() throws {
        let attributed = RichMarkdownDocument.makeAttributedString(from: "# 标题\n正文")
        let ranges = contentLineRanges(in: attributed.string as NSString)

        let headingRange = try XCTUnwrap(ranges.first)
        let bodyRange = try XCTUnwrap(ranges.last)
        let headingFont = try XCTUnwrap(
            attributed.attribute(.font, at: headingRange.location, effectiveRange: nil) as? NSFont
        )
        let bodyFont = try XCTUnwrap(
            attributed.attribute(.font, at: bodyRange.location, effectiveRange: nil) as? NSFont
        )
        let headingWeight = NSFontManager.shared.weight(of: headingFont)
        let bodyWeight = NSFontManager.shared.weight(of: bodyFont)

        XCTAssertGreaterThan(headingFont.pointSize, bodyFont.pointSize)
        XCTAssertGreaterThanOrEqual(headingWeight, bodyWeight)
    }

    func testRichMarkdownParagraphStylesAlignWithCardTokens() throws {
        let markdown = """
        正文
        > 引用
        - 列表
        ```swift
        print("hi")
        ```
        """
        let attributed = RichMarkdownDocument.makeAttributedString(from: markdown)
        let lines = contentLineTextsAndRanges(in: attributed.string as NSString)

        let bodyStyle = try paragraphStyle(in: attributed, matchingLine: "正文")
        XCTAssertEqual(bodyStyle.lineSpacing, MarkdownCardStyleTokens.editorLineSpacing, accuracy: 0.001)
        XCTAssertEqual(bodyStyle.paragraphSpacing, MarkdownCardStyleTokens.editorParagraphSpacing, accuracy: 0.001)

        let quoteStyle = try paragraphStyle(in: attributed, matchingLine: "引用")
        XCTAssertEqual(quoteStyle.lineSpacing, MarkdownCardStyleTokens.editorLineSpacing, accuracy: 0.001)
        XCTAssertEqual(quoteStyle.paragraphSpacing, MarkdownCardStyleTokens.editorQuoteParagraphSpacing, accuracy: 0.001)
        XCTAssertEqual(quoteStyle.headIndent, MarkdownCardStyleTokens.editorQuoteIndent, accuracy: 0.001)
        XCTAssertEqual(quoteStyle.firstLineHeadIndent, MarkdownCardStyleTokens.editorQuoteIndent, accuracy: 0.001)

        let listLine = try XCTUnwrap(lines.first { $0.text.hasPrefix("• ") })
        let listStyle = try paragraphStyle(in: attributed, range: listLine.range)
        XCTAssertEqual(listStyle.lineSpacing, MarkdownCardStyleTokens.editorLineSpacing, accuracy: 0.001)
        XCTAssertEqual(listStyle.paragraphSpacing, MarkdownCardStyleTokens.editorListParagraphSpacing, accuracy: 0.001)

        let codeStyle = try paragraphStyle(in: attributed, matchingLine: "print(\"hi\")")
        XCTAssertEqual(codeStyle.lineSpacing, MarkdownCardStyleTokens.editorLineSpacing, accuracy: 0.001)
        XCTAssertEqual(codeStyle.paragraphSpacing, MarkdownCardStyleTokens.editorCodeParagraphSpacing, accuracy: 0.001)
        XCTAssertEqual(codeStyle.headIndent, MarkdownCardStyleTokens.editorCodeIndent, accuracy: 0.001)
        XCTAssertEqual(codeStyle.firstLineHeadIndent, MarkdownCardStyleTokens.editorCodeIndent, accuracy: 0.001)
    }

    func testRichMarkdownTagLineUsesPrimaryColor() throws {
        let attributed = RichMarkdownDocument.makeAttributedString(from: "#项目/weimo #学习/SwiftUI")
        let color = try XCTUnwrap(
            attributed.attribute(.foregroundColor, at: 0, effectiveRange: nil) as? NSColor
        )
        let lightAppearance = try XCTUnwrap(NSAppearance(named: .aqua))
        let darkAppearance = try XCTUnwrap(NSAppearance(named: .darkAqua))

        assertColor(resolved(color, with: lightAppearance), hex: 0xCA4E21)
        assertColor(resolved(color, with: darkAppearance), hex: 0xF38144)
    }

    func testRichMarkdownDefaultTypingAttributesMatchBodyTypography() throws {
        let attributes = RichMarkdownDocument.defaultTypingAttributes()
        let font = try XCTUnwrap(attributes[.font] as? NSFont)
        let paragraphStyle = try XCTUnwrap(attributes[.paragraphStyle] as? NSParagraphStyle)
        let color = try XCTUnwrap(attributes[.foregroundColor] as? NSColor)
        let expectedBodyFont = NSFont.preferredFont(forTextStyle: .body)
        let lightAppearance = try XCTUnwrap(NSAppearance(named: .aqua))
        let darkAppearance = try XCTUnwrap(NSAppearance(named: .darkAqua))

        XCTAssertEqual(font.pointSize, expectedBodyFont.pointSize, accuracy: 0.001)
        XCTAssertEqual(paragraphStyle.lineSpacing, MarkdownCardStyleTokens.editorLineSpacing, accuracy: 0.001)
        XCTAssertEqual(paragraphStyle.paragraphSpacing, MarkdownCardStyleTokens.editorParagraphSpacing, accuracy: 0.001)
        assertColor(resolved(color, with: lightAppearance), hex: 0x1B232C)
        assertColor(resolved(color, with: darkAppearance), hex: 0xF3F1EC)
    }

    func testWeimoThemePalettesMatchWeimoReactTokens() throws {
        assertColor(WeimoTheme.light.background, hex: 0xF8F5F1)
        assertColor(WeimoTheme.light.foreground, hex: 0x1B232C)
        assertColor(WeimoTheme.light.panelSoft, hex: 0xF4F1EB)
        assertColor(WeimoTheme.light.primary, hex: 0xCA4E21)
        assertColor(WeimoTheme.light.accent, hex: 0xEEE9E2)

        assertColor(WeimoTheme.dark.background, hex: 0x161B22)
        assertColor(WeimoTheme.dark.foreground, hex: 0xF3F1EC)
        assertColor(WeimoTheme.dark.panelSoft, hex: 0x222830)
        assertColor(WeimoTheme.dark.primary, hex: 0xF38144)
        assertColor(WeimoTheme.dark.accent, hex: 0x272D35)
    }

    func testWeimoThemeDynamicNSColorsResolveForLightAndDarkAppearances() throws {
        let lightAppearance = try XCTUnwrap(NSAppearance(named: .aqua))
        let darkAppearance = try XCTUnwrap(NSAppearance(named: .darkAqua))

        assertColor(resolved(WeimoTheme.NSColors.primary, with: lightAppearance), hex: 0xCA4E21)
        assertColor(resolved(WeimoTheme.NSColors.primary, with: darkAppearance), hex: 0xF38144)
        assertColor(resolved(WeimoTheme.NSColors.accent, with: lightAppearance), hex: 0xEEE9E2)
        assertColor(resolved(WeimoTheme.NSColors.accent, with: darkAppearance), hex: 0x272D35)
    }

    func testHeatmapEmptyCellsStayDistinctFromHeatmapBackground() {
        assertColorsAreDistinct(
            WeimoTheme.heatmapResolvedColor(for: 0, colorScheme: .light),
            WeimoTheme.heatmapBackgroundResolvedColor(for: .light)
        )
        assertColorsAreDistinct(
            WeimoTheme.heatmapResolvedColor(for: 0, colorScheme: .dark),
            WeimoTheme.heatmapBackgroundResolvedColor(for: .dark)
        )
    }

    private func assertColor(
        _ color: NSColor,
        hex: UInt32,
        alpha: CGFloat = 1,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let srgb = color.usingColorSpace(.sRGB) ?? color
        let expectedRed = CGFloat((hex >> 16) & 0xFF) / 255
        let expectedGreen = CGFloat((hex >> 8) & 0xFF) / 255
        let expectedBlue = CGFloat(hex & 0xFF) / 255

        XCTAssertEqual(srgb.redComponent, expectedRed, accuracy: 0.001, file: file, line: line)
        XCTAssertEqual(srgb.greenComponent, expectedGreen, accuracy: 0.001, file: file, line: line)
        XCTAssertEqual(srgb.blueComponent, expectedBlue, accuracy: 0.001, file: file, line: line)
        XCTAssertEqual(srgb.alphaComponent, alpha, accuracy: 0.001, file: file, line: line)
    }

    private func contentLineRanges(in string: NSString) -> [NSRange] {
        var ranges: [NSRange] = []
        var cursor = 0

        while cursor < string.length {
            let fullRange = string.lineRange(for: NSRange(location: cursor, length: 0))
            let hasTrailingNewline = fullRange.length > 0
                && string.substring(with: NSRange(location: NSMaxRange(fullRange) - 1, length: 1)) == "\n"
            let contentRange = hasTrailingNewline
                ? NSRange(location: fullRange.location, length: fullRange.length - 1)
                : fullRange

            if contentRange.length > 0 {
                ranges.append(contentRange)
            }

            cursor = NSMaxRange(fullRange)
        }

        return ranges
    }

    private func contentLineTextsAndRanges(in string: NSString) -> [(text: String, range: NSRange)] {
        contentLineRanges(in: string).map { range in
            (string.substring(with: range), range)
        }
    }

    private func paragraphStyle(
        in attributed: NSAttributedString,
        matchingLine target: String
    ) throws -> NSParagraphStyle {
        let lines = contentLineTextsAndRanges(in: attributed.string as NSString)
        let line = try XCTUnwrap(lines.first { $0.text == target })
        return try paragraphStyle(in: attributed, range: line.range)
    }

    private func paragraphStyle(
        in attributed: NSAttributedString,
        range: NSRange
    ) throws -> NSParagraphStyle {
        try XCTUnwrap(
            attributed.attribute(.paragraphStyle, at: range.location, effectiveRange: nil) as? NSParagraphStyle
        )
    }

    private func resolved(_ color: NSColor, with appearance: NSAppearance) -> NSColor {
        var resolvedColor: NSColor?
        appearance.performAsCurrentDrawingAppearance {
            resolvedColor = color.usingColorSpace(.sRGB) ?? color
        }
        return resolvedColor ?? color
    }

    private func assertColorsAreDistinct(
        _ lhs: NSColor,
        _ rhs: NSColor,
        minimumDistance: CGFloat = 0.08,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let left = lhs.usingColorSpace(.sRGB) ?? lhs
        let right = rhs.usingColorSpace(.sRGB) ?? rhs
        let distance =
            abs(left.redComponent - right.redComponent) +
            abs(left.greenComponent - right.greenComponent) +
            abs(left.blueComponent - right.blueComponent) +
            abs(left.alphaComponent - right.alphaComponent)

        XCTAssertGreaterThan(distance, minimumDistance, file: file, line: line)
    }
}
