import XCTest
@testable import WeimoMac

final class MemoRenderModelTests: XCTestCase {
    func testMemoRenderModelKeepsAllMarkdownBlocks() {
        let markdown = """
        # WEIMO_FULL_PREVIEW_HEAD

        First paragraph with enough text to ensure this note would have been clipped in the old summary mode.

        Second paragraph keeps extending the content so we can verify full block rendering.

        - list item alpha
        - list item beta

        > quoted block content

        WEIMO_FULL_PREVIEW_TAIL
        """

        let memo = makeMemo(content: markdown)
        let renderModel = MemoRenderModel(memo: memo)
        let expectedBlocks = MemoContent.blocks(for: markdown)

        XCTAssertEqual(renderModel.previewBlocks, expectedBlocks)
        XCTAssertGreaterThan(renderModel.previewBlocks.count, 4)
    }

    func testMemoRenderModelPreservesLeadingHeadingBlock() {
        let markdown = """
        # Heading stays in card

        Body paragraph after heading.
        """

        let renderModel = MemoRenderModel(memo: makeMemo(content: markdown))

        XCTAssertEqual(renderModel.previewBlocks.first, .heading(level: 1, text: "Heading stays in card"))
        XCTAssertTrue(
            renderModel.previewBlocks.contains(where: {
                if case let .paragraph(text) = $0 {
                    return text == "Body paragraph after heading."
                }
                return false
            })
        )
    }

    func testCardFullStyleDisablesPreviewTruncationLimits() {
        let style = MarkdownPreviewView.Style.cardFull

        XCTAssertNil(style.textLineLimit)
        XCTAssertNil(style.listLineLimit)
        XCTAssertNil(style.codeLineLimit)
        XCTAssertNil(style.maximumListItems)
        XCTAssertNil(style.maximumTableRows)
    }

    private func makeMemo(content: String, id: MemoID = 1) -> Memo {
        let date = Date(timeIntervalSince1970: 1_700_000_000)
        return Memo(
            id: id,
            createdAt: date,
            updatedAt: date,
            tags: ["项目/weimo/mac"],
            content: content
        )
    }
}
