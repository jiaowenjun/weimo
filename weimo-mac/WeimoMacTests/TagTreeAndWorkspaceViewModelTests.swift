import XCTest
@testable import WeimoMac

@MainActor
final class TagTreeAndWorkspaceViewModelTests: XCTestCase {
    func testTagTreeIndexBuildsAncestorChainAndVisibleRows() {
        let index = TagTreeIndex(root: Self.makeTagTree())

        XCTAssertEqual(index.defaultExpandedTags, [])
        XCTAssertEqual(index.ancestorTags(for: "工作/规划/季度"), ["工作", "工作/规划"])
        XCTAssertEqual(
            index.visibleRows(expandedTags: index.defaultExpandedTags).map(\.tag),
            ["工作", "学习", "生活"]
        )

        let revealedTags = index.expandedTags(
            revealing: "工作/规划/季度",
            from: index.defaultExpandedTags
        )

        XCTAssertTrue(revealedTags.contains("工作/规划"))
        XCTAssertEqual(
            index.visibleRows(expandedTags: revealedTags).map(\.tag),
            ["工作", "工作/规划", "工作/规划/季度", "工作/研发", "学习", "生活"]
        )
    }

    func testFilterRefreshUsesLatestSelectionWhenOlderTaskFinishesLater() async {
        let service = WorkspaceViewModelTestService(
            memos: Self.makeMemos(),
            searchDelayByKey: [
                "工作": 250,
                "项目": 20,
            ]
        )
        let viewModel = WorkspaceViewModel(
            service: service,
            sessionStore: SessionStore(storage: InMemoryTokenStorage(token: "token"))
        )

        await viewModel.reloadWorkspace()
        viewModel.selectTag("工作")
        viewModel.selectTag("项目")
        try? await Task.sleep(for: .milliseconds(360))

        XCTAssertEqual(viewModel.selectedTag, "项目")
        XCTAssertEqual(viewModel.memos.map(\.id), [2])
        XCTAssertEqual(service.searchQueries.last?.tag, "项目")
        XCTAssertTrue(service.searchQueries.contains(where: { $0.tag == "项目" }))
    }

    func testSelectingSameTagDoesNotTriggerAnotherRefresh() async {
        let service = WorkspaceViewModelTestService(memos: Self.makeMemos())
        let viewModel = WorkspaceViewModel(
            service: service,
            sessionStore: SessionStore(storage: InMemoryTokenStorage(token: "token"))
        )

        await viewModel.reloadWorkspace()
        viewModel.selectTag("项目")
        try? await Task.sleep(for: .milliseconds(80))
        let searchCountAfterFirstSelection = service.searchQueries.count

        viewModel.selectTag("项目")
        try? await Task.sleep(for: .milliseconds(80))

        XCTAssertEqual(service.searchQueries.count, searchCountAfterFirstSelection)
    }

    func testSaveDraftForEditUpdatesMemoAndRenderModel() async {
        let service = WorkspaceViewModelTestService(memos: Self.makeMemos())
        let viewModel = WorkspaceViewModel(
            service: service,
            sessionStore: SessionStore(storage: InMemoryTokenStorage(token: "token"))
        )

        await viewModel.reloadWorkspace()
        guard let originalMemo = viewModel.memos.first(where: { $0.id == 2 }) else {
            XCTFail("Missing memo to edit")
            return
        }

        let draft = MemoEditorDraft(
            mode: .edit(originalMemo),
            initialMarkdown: MemoContent.appendTags(content: originalMemo.content, tags: originalMemo.tags)
        )
        let updatedMarkdown = "更新后的正文\n\n#项目/weimo/mac #项目/回归"
        await viewModel.saveDraft(draft, markdown: updatedMarkdown)

        guard let updatedMemo = viewModel.memos.first(where: { $0.id == originalMemo.id }) else {
            XCTFail("Edited memo not found")
            return
        }

        XCTAssertEqual(updatedMemo.content, "更新后的正文")
        XCTAssertEqual(updatedMemo.tags, ["项目/weimo/mac", "项目/回归"])

        guard let renderModel = viewModel.memoRenderModels.first(where: { $0.id == originalMemo.id }) else {
            XCTFail("Render model missing after edit")
            return
        }

        XCTAssertEqual(renderModel.memo.content, "更新后的正文")
        XCTAssertFalse(renderModel.previewBlocks.isEmpty)
    }

    func testDeleteMemoRemovesMemoAndRenderModel() async {
        let service = WorkspaceViewModelTestService(memos: Self.makeMemos())
        let viewModel = WorkspaceViewModel(
            service: service,
            sessionStore: SessionStore(storage: InMemoryTokenStorage(token: "token"))
        )

        await viewModel.reloadWorkspace()
        guard let targetMemo = viewModel.memos.first(where: { $0.id == 2 }) else {
            XCTFail("Missing memo to delete")
            return
        }

        await viewModel.deleteMemo(targetMemo)

        XCTAssertFalse(viewModel.memos.contains(where: { $0.id == targetMemo.id }))
        XCTAssertFalse(viewModel.memoRenderModels.contains(where: { $0.id == targetMemo.id }))
    }
}

private extension TagTreeAndWorkspaceViewModelTests {
    static func makeTagTree() -> TagTree {
        TagTree(
            label: "root",
            tag: "",
            itemCount: 6,
            children: [
                TagTree(
                    label: "工作",
                    tag: "工作",
                    itemCount: 3,
                    children: [
                        TagTree(
                            label: "规划",
                            tag: "工作/规划",
                            itemCount: 2,
                            children: [
                                TagTree(
                                    label: "季度",
                                    tag: "工作/规划/季度",
                                    itemCount: 1,
                                    children: []
                                ),
                            ]
                        ),
                        TagTree(
                            label: "研发",
                            tag: "工作/研发",
                            itemCount: 1,
                            children: []
                        ),
                    ]
                ),
                TagTree(
                    label: "学习",
                    tag: "学习",
                    itemCount: 2,
                    children: [
                        TagTree(
                            label: "SwiftUI",
                            tag: "学习/SwiftUI",
                            itemCount: 2,
                            children: []
                        ),
                    ]
                ),
                TagTree(
                    label: "生活",
                    tag: "生活",
                    itemCount: 1,
                    children: [
                        TagTree(
                            label: "回顾",
                            tag: "生活/回顾",
                            itemCount: 1,
                            children: []
                        ),
                    ]
                ),
            ]
        )
    }

    static func makeMemos() -> [Memo] {
        [
            makeMemo(
                id: 1,
                year: 2026,
                month: 3,
                day: 27,
                hour: 9,
                minute: 0,
                tags: ["工作/规划/季度"]
            ),
            makeMemo(
                id: 2,
                year: 2026,
                month: 3,
                day: 27,
                hour: 10,
                minute: 0,
                tags: ["项目/weimo/mac"]
            ),
            makeMemo(
                id: 3,
                year: 2026,
                month: 3,
                day: 26,
                hour: 21,
                minute: 0,
                tags: ["学习/SwiftUI"]
            ),
        ]
    }

    static func makeMemo(
        id: MemoID,
        year: Int,
        month: Int,
        day: Int,
        hour: Int,
        minute: Int,
        tags: [String]
    ) -> Memo {
        let date = Calendar(identifier: .gregorian).date(
            from: DateComponents(
                year: year,
                month: month,
                day: day,
                hour: hour,
                minute: minute
            )
        ) ?? Date()

        return Memo(
            id: id,
            createdAt: date,
            updatedAt: date,
            tags: tags,
            content: "memo-\(id)"
        )
    }
}

@MainActor
private final class WorkspaceViewModelTestService: WeimoServicing {
    private let currentUser = UserView(username: "demo", nickname: "Demo")
    private let tagTree = TagTreeAndWorkspaceViewModelTests.makeTagTree()
    private let searchDelayByKey: [String: Int]
    private var memos: [Memo]

    private(set) var searchQueries: [MemoSearchQuery] = []

    init(memos: [Memo], searchDelayByKey: [String: Int] = [:]) {
        self.memos = memos
        self.searchDelayByKey = searchDelayByKey
    }

    func login(username: String, password: String) async throws {}

    func getCurrentUser() async throws -> UserView {
        currentUser
    }

    func getStats() async throws -> Stats {
        Stats(noteCount: memos.count, tagCount: 3, wordCount: 0, dailyNoteCount: [])
    }

    func getTagTree() async throws -> TagTree {
        tagTree
    }

    func searchMemos(query: MemoSearchQuery, cursor: String?, pageSize: Int) async throws -> MemoSearchPage {
        searchQueries.append(query)

        if let key = query.tag ?? query.text?.contains,
           let delay = searchDelayByKey[key] {
            try? await Task.sleep(for: .milliseconds(delay))
        }

        let filtered = memos.filter { memo in
            let tagMatches = query.tag.map { tag in
                memo.tags.contains(where: { $0 == tag || $0.hasPrefix("\(tag)/") })
            } ?? true
            let textMatches = query.text.map { text in
                memo.content.localizedCaseInsensitiveContains(text.contains)
            } ?? true
            let dateMatches = query.createdAt.map { $0.matches(date: memo.createdAt) } ?? true
            return tagMatches && textMatches && dateMatches
        }
        .sorted {
            if $0.createdAt == $1.createdAt {
                return $0.id > $1.id
            }

            return $0.createdAt > $1.createdAt
        }

        let pageItems = Array(filtered.prefix(pageSize))
        let hasMore = filtered.count > pageItems.count

        return MemoSearchPage(
            items: pageItems,
            nextCursor: hasMore ? pageItems.last.map { String($0.id) } : nil,
            hasMore: hasMore,
            totalCount: filtered.count
        )
    }

    func getMemos(ids: [MemoID]) async throws -> [Memo] {
        memos.filter { ids.contains($0.id) }
    }

    func createMemo(payload: MemoPayload) async throws -> MemoID {
        let newID = (memos.map(\.id).max() ?? 0) + 1
        let now = Date()
        memos.insert(
            Memo(id: newID, createdAt: now, updatedAt: now, tags: payload.tags, content: payload.content),
            at: 0
        )
        return newID
    }

    func updateMemo(id: MemoID, payload: MemoUpdatePayload) async throws -> MemoID {
        guard let index = memos.firstIndex(where: { $0.id == id }) else {
            throw APIError.httpStatus(404, "笔记不存在。")
        }

        let current = memos[index]
        memos[index] = Memo(
            id: current.id,
            createdAt: current.createdAt,
            updatedAt: Date(),
            tags: payload.tags ?? current.tags,
            content: payload.content ?? current.content
        )
        return id
    }

    func deleteMemo(id: MemoID) async throws -> MemoID {
        memos.removeAll { $0.id == id }
        return id
    }
}
