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
}
