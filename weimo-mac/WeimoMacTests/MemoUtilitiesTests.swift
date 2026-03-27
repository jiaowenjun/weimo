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
}
