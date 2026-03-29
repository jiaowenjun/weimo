import Foundation
import Testing
@testable import weimo

struct DTOMappingTests {
    @Test func readingMemoFromDTO() throws {
        let dto = MemoDTO(
            id: 42,
            ctUTC: [2026, 87, 8, 0, 0, 0, 0, 0, 0],
            mtUTC: [2026, 87, 12, 30, 0, 0, 0, 0, 0],
            tags: ["写作", "方法"],
            content: "测试内容"
        )

        let memo = ReadingMemo(dto: dto)

        #expect(memo.id == 42)
        #expect(memo.content == "测试内容")

        let calendar = Calendar(identifier: .gregorian)
        let utc = TimeZone(identifier: "UTC")!
        let components = calendar.dateComponents(in: utc, from: memo.updatedAt)
        #expect(components.year == 2026)
        #expect(components.month == 3)
        #expect(components.day == 28)
        #expect(components.hour == 12)
        #expect(components.minute == 30)
    }

    @Test func tagTreeNodeFromMeta() {
        let meta = TagTreeMetaDTO(
            label: "",
            tag: "",
            itemCount: 3,
            children: [
                TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: []),
                TagTreeMetaDTO(
                    label: "方法",
                    tag: "方法",
                    itemCount: 2,
                    children: [
                        TagTreeMetaDTO(label: "结构", tag: "方法/结构", itemCount: 1, children: []),
                    ]
                ),
            ]
        )

        let roots = TagTreeNode.sidebarRoots(from: meta)

        #expect(roots.count == 2)
        #expect(roots[0].path == "写作")
        #expect(roots[0].displayTitle == "写作")
        #expect(roots[0].children == nil)
        #expect(roots[1].path == "方法")
        #expect(roots[1].children?.count == 1)
        #expect(roots[1].children?.first?.path == "方法/结构")
    }

    @Test func currentUserDisplayNamePrefersNickname() {
        let user = CurrentUser(username: "jwj", nickname: "文均")
        #expect(user.displayName == "文均")
    }

    @Test func currentUserDisplayNameFallsBackToUsername() {
        let user = CurrentUser(username: "jwj", nickname: "  ")
        #expect(user.displayName == "jwj")
    }

    @Test func memoSearchRequestDTOWithTextFilter() throws {
        let dto = MemoSearchRequestDTO(
            pageSize: 8,
            tag: "写作",
            cursor: nil,
            text: MemoTextFilter(contains: "武侠")
        )

        let data = try JSONEncoder().encode(dto)
        let json = try JSONSerialization.jsonObject(with: data) as! [String: Any]

        #expect(json["page_size"] as? Int == 8)
        #expect(json["tag"] as? String == "写作")
        #expect(json["cursor"] == nil)
        let text = json["text"] as? [String: Any]
        #expect(text?["contains"] as? String == "武侠")
    }

    @Test func memoSearchRequestDTOOmitsEmptyTextFilter() throws {
        let dto = MemoSearchRequestDTO(pageSize: 8, tag: nil, cursor: nil, text: nil)
        let data = try JSONEncoder().encode(dto)
        let json = try JSONSerialization.jsonObject(with: data) as! [String: Any]

        #expect(json["text"] == nil)
    }
}
