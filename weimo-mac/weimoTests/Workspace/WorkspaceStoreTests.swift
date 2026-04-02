import Foundation
import Testing
@testable import weimo

@MainActor
struct WorkspaceStoreTests {
    @Test func beginEditingSeedsEditorWithMemoContentAndTags() {
        let store = makeStore()
        let memo = ReadingMemo(
            id: 42,
            content: "已有内容",
            tags: ["写作", "方法/结构"],
            updatedAt: .now
        )

        store.beginEditing(memo)

        #expect(store.memoEditor?.memoID == 42)
        #expect(store.memoEditor?.content == "已有内容")
        #expect(store.memoEditor?.selectedTags == ["写作", "方法/结构"])
        #expect(store.isPresentingEditor)
    }

    @Test func beginComposingUsesSelectedTagWhenPreferenceEnabled() {
        let store = makeStore(composeWithSelectedTag: true)
        store.tagSidebarStore.selectTag("写作/结构")

        store.beginComposing()

        #expect(store.memoEditor?.selectedTags == ["写作/结构"])
    }

    @Test func beginComposingIgnoresSelectedTagWhenPreferenceDisabled() {
        let store = makeStore(composeWithSelectedTag: false)
        store.tagSidebarStore.selectTag("写作/结构")

        store.beginComposing()

        #expect(store.memoEditor?.selectedTags.isEmpty == true)
    }

    @Test func deleteMemoReloadsCurrentListAndStatsAfterSuccess() async {
        let memoService = WorkspaceMemoService()
        let userService = WorkspaceUserService()
        let store = makeStore(memoService: memoService, userService: userService)
        let memo = ReadingMemo(id: 7, content: "待删除", tags: [], updatedAt: .now)

        await store.memoListStore.loadFirstPage()
        let searchCountBeforeDelete = await memoService.searchCount

        await store.deleteMemo(memo)

        let deletedIDs = await memoService.deletedIDs
        let searchCountAfterDelete = await memoService.searchCount
        let statsFetchCount = await userService.statsFetchCount
        #expect(deletedIDs == [7])
        #expect(searchCountAfterDelete == searchCountBeforeDelete + 1)
        #expect(statsFetchCount == 1)
        #expect(store.deletingMemoID == nil)
        #expect(store.deleteError == nil)
    }

    @Test func deleteMemoSurfacesUnauthorizedAndTriggersAuthHandler() async {
        let authFailureCounter = AuthFailureCounter()
        let service = WorkspaceMemoService(deleteError: AppError.unauthorized)
        let store = makeStore(
            memoService: service,
            onUnauthorized: {
                await authFailureCounter.increment()
            }
        )
        let memo = ReadingMemo(id: 9, content: "待删除", tags: [], updatedAt: .now)

        await store.deleteMemo(memo)

        #expect(store.deleteError == .unauthorized)
        let deletedIDs = await service.deletedIDs
        #expect(deletedIDs.isEmpty)
        let unauthorizedCount = await authFailureCounter.count
        #expect(unauthorizedCount == 1)
    }

    @Test func updateDateValuePushesParsedDateFilterIntoMemoQuery() {
        let store = makeStore()

        store.updateDateMode(.month)
        store.updateDateValue("2026-04")

        #expect(store.memoListStore.query.dateFilter == .month(year: 2026, month: 4))
    }

    private func makeStore(
        composeWithSelectedTag: Bool = true,
        memoService: any MemoService = WorkspaceMemoService(),
        userService: any UserService = WorkspaceUserService(),
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void = {}
    ) -> WorkspaceStore {
        WorkspaceStore(
            tagService: StubTagService(),
            memoService: memoService,
            userService: userService,
            preferences: WorkspacePreferences(
                theme: .system,
                composeWithSelectedTag: composeWithSelectedTag,
                showsStatsPanel: true,
                showsDebugDetails: false,
                userDefaults: nil
            ),
            onUnauthorized: onUnauthorized
        )
    }
}

private struct StubTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
    }

    func rename(oldTag: String, newTag: String) async throws {
        _ = oldTag
        _ = newTag
    }
}

private actor WorkspaceMemoService: MemoService {
    private(set) var deletedIDs: [Int] = []
    private(set) var searchCount = 0
    let deleteError: (any Error)?

    init(deleteError: (any Error)? = nil) {
        self.deleteError = deleteError
    }

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        _ = request
        searchCount += 1
        return MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        _ = request
        return 1
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        _ = request
        return id
    }

    func delete(id: Int) async throws -> Int {
        if let deleteError {
            throw deleteError
        }
        deletedIDs.append(id)
        return id
    }
}

private actor WorkspaceUserService: UserService {
    private(set) var statsFetchCount = 0

    func fetchCurrentUser() async throws -> CurrentUser {
        CurrentUser(username: "workspace-user", nickname: "工作台用户")
    }

    func fetchStats() async throws -> WorkspaceStats {
        statsFetchCount += 1
        return WorkspaceStats(noteCount: 3, tagCount: 2, wordCount: 128, dailyNoteCount: [])
    }
}

private actor AuthFailureCounter {
    private(set) var count = 0

    func increment() {
        count += 1
    }
}
