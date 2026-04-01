import Foundation
import Testing
@testable import weimo

@MainActor
struct WorkspaceStoreTests {
    @Test func beginEditingSeedsEditorWithMemoContentAndTags() {
        let store = WorkspaceStore(
            tagService: StubTagService(),
            memoService: WorkspaceMemoService(),
            onUnauthorized: {}
        )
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

    @Test func deleteMemoReloadsCurrentListAfterSuccess() async {
        let service = WorkspaceMemoService()
        let store = WorkspaceStore(
            tagService: StubTagService(),
            memoService: service,
            onUnauthorized: {}
        )
        let memo = ReadingMemo(id: 7, content: "待删除", tags: [], updatedAt: .now)

        await store.memoListStore.loadFirstPage()
        let searchCountBeforeDelete = await service.searchCount

        await store.deleteMemo(memo)

        let deletedIDs = await service.deletedIDs
        let searchCountAfterDelete = await service.searchCount
        #expect(deletedIDs == [7])
        #expect(searchCountAfterDelete == searchCountBeforeDelete + 1)
        #expect(store.deletingMemoID == nil)
        #expect(store.deleteError == nil)
    }

    @Test func deleteMemoSurfacesUnauthorizedAndTriggersAuthHandler() async {
        let authFailureCounter = AuthFailureCounter()
        let service = WorkspaceMemoService(deleteError: AppError.unauthorized)
        let store = WorkspaceStore(
            tagService: StubTagService(),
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
}

private struct StubTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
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

private actor AuthFailureCounter {
    private(set) var count = 0

    func increment() {
        count += 1
    }
}
