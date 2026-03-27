import XCTest
@testable import WeimoMac

@MainActor
final class MemoPreviewCacheTests: XCTestCase {
    func testBlocksRespectMaximumBlockCount() {
        let unique = UUID().uuidString
        let markdown = """
        # 标题 \(unique)

        第一段正文

        - 列表项 A
        - 列表项 B
        """

        let oneBlock = MemoPreviewCache.shared.blocks(for: markdown, maximumBlockCount: 1)
        let twoBlocks = MemoPreviewCache.shared.blocks(for: markdown, maximumBlockCount: 2)
        let allBlocks = MemoPreviewCache.shared.blocks(for: markdown, maximumBlockCount: nil)

        XCTAssertEqual(oneBlock.count, 1)
        XCTAssertEqual(twoBlocks.count, 2)
        XCTAssertGreaterThanOrEqual(allBlocks.count, 3)
    }

    func testBlocksChangeAfterMarkdownUpdate() {
        let unique = UUID().uuidString
        let original = "旧内容 \(unique)"
        let updated = "新内容 \(unique)\n\n- 新列表项"

        let originalBlocks = MemoPreviewCache.shared.blocks(for: original, maximumBlockCount: nil)
        let updatedBlocks = MemoPreviewCache.shared.blocks(for: updated, maximumBlockCount: nil)

        XCTAssertNotEqual(originalBlocks, updatedBlocks)
    }

    func testAttributedStringCachesReturnStableValueForSameInput() {
        let markdown = "**Bold** and `code` \(UUID().uuidString)"

        let inlineA = MemoPreviewCache.shared.inlineAttributedString(for: markdown)
        let inlineB = MemoPreviewCache.shared.inlineAttributedString(for: markdown)
        let previewA = MemoPreviewCache.shared.previewAttributedString(for: markdown)
        let previewB = MemoPreviewCache.shared.previewAttributedString(for: markdown)

        XCTAssertEqual(inlineA, inlineB)
        XCTAssertEqual(previewA, previewB)
    }
}
