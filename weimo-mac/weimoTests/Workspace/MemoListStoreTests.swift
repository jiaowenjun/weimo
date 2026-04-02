import Foundation
import Testing
@testable import weimo

struct MemoListStoreTests {
    private static let samplePage = MemoSearchPageDTO(
        items: [
            MemoDTO(id: 2, ctUTC: [2026, 86, 8, 30, 0, 0, 0, 0, 0], mtUTC: [2026, 86, 20, 15, 0, 0, 0, 0, 0], tags: ["写作"], content: "第一条"),
            MemoDTO(id: 1, ctUTC: [2026, 87, 9, 30, 0, 0, 0, 0, 0], mtUTC: [2026, 87, 9, 30, 0, 0, 0, 0, 0], tags: ["随想"], content: "第二条"),
        ],
        nextCursor: "cursor-2",
        hasMore: true,
        totalCount: 4
    )

    private static let secondPage = MemoSearchPageDTO(
        items: [
            MemoDTO(id: 3, ctUTC: [2026, 85, 10, 0, 0, 0, 0, 0, 0], mtUTC: [2026, 85, 10, 0, 0, 0, 0, 0, 0], tags: ["写作"], content: "第三条"),
        ],
        nextCursor: nil,
        hasMore: false,
        totalCount: 4
    )

    @Test @MainActor func loadFirstPageMapsDTOsToDomainModels() async {
        let store = MemoListStore(memoService: StubMemoService(page: Self.samplePage))

        await store.loadFirstPage()

        #expect(store.memos.map(\.id) == [2, 1])
        #expect(store.memos.map(\.content) == ["第一条", "第二条"])
        #expect(store.nextCursor == "cursor-2")
        #expect(store.isLoadingFirstPage == false)
        #expect(store.firstPageError == nil)
    }

    @Test @MainActor func loadFirstPageWithTagFilter() async {
        let recorder = MemoRequestRecorder(page: Self.samplePage)
        let store = MemoListStore(memoService: recorder)
        store.updateTag("写作")

        await Task.yield()
        for _ in 0..<10 { await Task.yield() }

        await store.loadFirstPage()

        let records = await recorder.records
        let lastRecord = records.last
        #expect(lastRecord?.tag == "写作")
    }

    @Test @MainActor func updateTagTriggersReload() async {
        let recorder = MemoRequestRecorder(page: Self.samplePage)
        let store = MemoListStore(memoService: recorder)

        await store.loadFirstPage()
        let countBefore = await recorder.records.count

        store.updateTag("写作")

        for _ in 0..<30 { await Task.yield() }

        let countAfter = await recorder.records.count
        #expect(countAfter > countBefore)
    }

    @Test @MainActor func updateDateFilterTriggersReloadWithCreatedAtPayload() async {
        let recorder = MemoRequestRecorder(page: Self.samplePage)
        let store = MemoListStore(memoService: recorder)

        store.updateDateFilter(.month(year: 2026, month: 4))

        for _ in 0..<30 { await Task.yield() }

        let records = await recorder.records
        let lastRecord = records.last
        #expect(lastRecord?.createdAt == .month(year: 2026, month: 4))
    }

    @Test @MainActor func loadMoreAppendsNextPage() async {
        let service = PaginatedMemoService(
            firstPage: Self.samplePage,
            secondPage: Self.secondPage
        )
        let store = MemoListStore(memoService: service)

        await store.loadFirstPage()
        await store.loadMore()

        #expect(store.memos.count == 3)
        #expect(store.memos.map(\.content) == ["第一条", "第二条", "第三条"])
        #expect(store.nextCursor == nil)
        #expect(store.hasMore == false)
    }

    @Test @MainActor func loadMoreDoesNothingWhenNoCursor() async {
        let page = MemoSearchPageDTO(
            items: [MemoDTO(id: 1, ctUTC: [2026, 87, 9, 0, 0, 0, 0, 0, 0], mtUTC: [2026, 87, 9, 0, 0, 0, 0, 0, 0], tags: [], content: "only")],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )
        let recorder = MemoRequestRecorder(page: page)
        let store = MemoListStore(memoService: recorder)

        await store.loadFirstPage()
        await store.loadMore()

        let records = await recorder.records
        #expect(records.count == 1)
    }

    @Test @MainActor func retryLoadMoreAfterFailure() async {
        let service = FailThenSucceedMemoService(
            firstPage: Self.samplePage,
            secondPage: Self.secondPage
        )
        let store = MemoListStore(memoService: service)

        await store.loadFirstPage()
        await store.loadMore()

        #expect(store.loadMoreError != nil)
        #expect(store.memos.count == 2)

        await store.retryLoadMore()

        #expect(store.loadMoreError == nil)
        #expect(store.memos.count == 3)
    }

    @Test @MainActor func staleResponseDoesNotOverwriteNewerState() async {
        let gate = MemoSearchGate()
        let store = MemoListStore(memoService: GatedMemoService(gate: gate))

        let oldLoadTask = Task {
            await store.loadFirstPage()
        }

        for _ in 0..<20 {
            if await gate.isSuspended { break }
            await Task.yield()
        }

        store.invalidate()

        let freshPage = MemoSearchPageDTO(
            items: [MemoDTO(id: 99, ctUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0], mtUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0], tags: [], content: "fresh")],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )

        await gate.resume(with: freshPage)
        await oldLoadTask.value

        #expect(store.memos.isEmpty)
        #expect(store.isLoadingFirstPage == false)
    }

    @Test @MainActor func invalidateClearsAllState() async {
        let store = MemoListStore(memoService: StubMemoService(page: Self.samplePage))

        await store.loadFirstPage()
        #expect(!store.memos.isEmpty)

        store.invalidate()

        #expect(store.memos.isEmpty)
        #expect(store.nextCursor == nil)
        #expect(store.isLoadingFirstPage == false)
        #expect(store.isLoadingMore == false)
        #expect(store.firstPageError == nil)
        #expect(store.loadMoreError == nil)
    }

    @Test @MainActor func unauthorizedFailureTriggersAuthHandler() async {
        let authFailureCounter = AuthFailureCounter()
        let store = MemoListStore(
            memoService: UnauthorizedMemoService(),
            onUnauthorized: {
                await authFailureCounter.increment()
            }
        )

        await store.loadFirstPage()

        #expect(store.firstPageError == .unauthorized)
        let unauthorizedCount = await authFailureCounter.count
        #expect(unauthorizedCount == 1)
    }
}

private struct StubMemoService: MemoService {
    let page: MemoSearchPageDTO
    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO { page }
    func create(_ request: MemoCreateRequestDTO) async throws -> Int { 0 }
    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int { id }
    func delete(id: Int) async throws -> Int { id }
}

private actor MemoRequestRecorder: MemoService {
    let page: MemoSearchPageDTO
    private(set) var records: [MemoSearchRequestDTO] = []

    init(page: MemoSearchPageDTO) { self.page = page }

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        records.append(request)
        return page
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        _ = request
        return 0
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        _ = request
        return id
    }

    func delete(id: Int) async throws -> Int {
        id
    }
}

private struct PaginatedMemoService: MemoService {
    let firstPage: MemoSearchPageDTO
    let secondPage: MemoSearchPageDTO

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        request.cursor == nil ? firstPage : secondPage
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        _ = request
        return 0
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        _ = request
        return id
    }

    func delete(id: Int) async throws -> Int {
        id
    }
}

private final class FailThenSucceedMemoService: MemoService {
    let firstPage: MemoSearchPageDTO
    let secondPage: MemoSearchPageDTO
    private var loadMoreAttempts = 0

    init(firstPage: MemoSearchPageDTO, secondPage: MemoSearchPageDTO) {
        self.firstPage = firstPage
        self.secondPage = secondPage
    }

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        if request.cursor == nil { return firstPage }
        loadMoreAttempts += 1
        if loadMoreAttempts == 1 { throw URLError(.cannotConnectToHost) }
        return secondPage
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        _ = request
        return 0
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        _ = request
        return id
    }

    func delete(id: Int) async throws -> Int {
        id
    }
}

private actor MemoSearchGate {
    private var continuation: CheckedContinuation<MemoSearchPageDTO, Never>?

    var isSuspended: Bool { continuation != nil }

    func wait() async -> MemoSearchPageDTO {
        await withCheckedContinuation { cont in
            continuation = cont
        }
    }

    func resume(with page: MemoSearchPageDTO) {
        continuation?.resume(returning: page)
        continuation = nil
    }
}

private struct GatedMemoService: MemoService {
    let gate: MemoSearchGate
    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        await gate.wait()
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        _ = request
        return 0
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        _ = request
        return id
    }

    func delete(id: Int) async throws -> Int {
        id
    }
}

private struct UnauthorizedMemoService: MemoService {
    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        throw AppError.unauthorized
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        _ = request
        return 0
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        _ = request
        return id
    }

    func delete(id: Int) async throws -> Int {
        id
    }
}

private actor AuthFailureCounter {
    private(set) var count = 0

    func increment() {
        count += 1
    }
}
