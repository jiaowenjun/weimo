import XCTest
@testable import WeimoMac

@MainActor
final class AppSettingsAndSessionTests: XCTestCase {
    func testSettingsPersistAndLoad() {
        let suiteName = "weimo-tests-\(UUID().uuidString)"
        let defaults = UserDefaults(suiteName: suiteName)!
        defer { defaults.removePersistentDomain(forName: suiteName) }

        let settings = AppSettings(
            serverBaseURL: "http://localhost:8000",
            appearancePreference: .dark
        )
        settings.persist(to: defaults)

        XCTAssertEqual(AppSettings.load(from: defaults), settings)
    }

    func testSessionStorePersistsAndClearsToken() {
        let storage = InMemoryTokenStorage()
        let sessionStore = SessionStore(storage: storage)

        sessionStore.setAccessToken("abc123")
        XCTAssertEqual(sessionStore.accessToken, "abc123")
        XCTAssertEqual(storage.loadAccessToken(), "abc123")

        sessionStore.clear()
        XCTAssertNil(sessionStore.accessToken)
        XCTAssertNil(storage.loadAccessToken())
    }
}

@MainActor
final class WorkspaceViewModelInfiniteScrollTests: XCTestCase {
    func testLoadMoreIfNeededDoesNotPrefetchOutsideThreshold() async {
        let service = WorkspaceViewModelPaginationTestService(memos: makeMemos(count: 25))
        let viewModel = makeViewModel(service: service)

        await viewModel.loadIfNeeded()
        XCTAssertEqual(service.searchCallCount, 1)
        XCTAssertEqual(viewModel.memos.count, 20)

        await viewModel.loadMoreIfNeeded(currentMemoID: viewModel.memos[10].id)

        XCTAssertEqual(service.searchCallCount, 1)
        XCTAssertEqual(viewModel.memos.count, 20)
        XCTAssertTrue(viewModel.hasMore)
    }

    func testLoadMoreIfNeededPrefetchesWithinThreshold() async {
        let service = WorkspaceViewModelPaginationTestService(memos: makeMemos(count: 25))
        let viewModel = makeViewModel(service: service)

        await viewModel.loadIfNeeded()

        let triggerMemoID = viewModel.memos[viewModel.memos.count - 3].id
        await viewModel.loadMoreIfNeeded(currentMemoID: triggerMemoID)

        XCTAssertEqual(service.searchCallCount, 2)
        XCTAssertEqual(viewModel.memos.count, 25)
        XCTAssertFalse(viewModel.hasMore)
    }

    func testLoadMoreIfNeededDoesNothingWhenNoMorePagesRemain() async {
        let service = WorkspaceViewModelPaginationTestService(memos: makeMemos(count: 20))
        let viewModel = makeViewModel(service: service)

        await viewModel.loadIfNeeded()
        XCTAssertFalse(viewModel.hasMore)

        await viewModel.loadMoreIfNeeded(currentMemoID: viewModel.memos.last!.id)

        XCTAssertEqual(service.searchCallCount, 1)
        XCTAssertEqual(viewModel.memos.count, 20)
    }

    func testConcurrentPrefetchTriggersOnlyOneAdditionalRequest() async {
        let service = WorkspaceViewModelPaginationTestService(
            memos: makeMemos(count: 40),
            searchDelay: .milliseconds(100)
        )
        let viewModel = makeViewModel(service: service)

        await viewModel.loadIfNeeded()

        let triggerMemoID = viewModel.memos.last!.id
        await withTaskGroup(of: Void.self) { group in
            for _ in 0..<3 {
                group.addTask {
                    await viewModel.loadMoreIfNeeded(currentMemoID: triggerMemoID)
                }
            }
        }

        XCTAssertEqual(service.searchCallCount, 2)
        XCTAssertEqual(viewModel.memos.count, 40)
        XCTAssertFalse(viewModel.hasMore)
    }

    private func makeViewModel(service: any WeimoServicing) -> WorkspaceViewModel {
        WorkspaceViewModel(
            service: service,
            sessionStore: SessionStore(storage: InMemoryTokenStorage(token: "test-token"))
        )
    }

    private func makeMemos(count: Int) -> [Memo] {
        let calendar = Calendar(identifier: .gregorian)
        let anchorDate = calendar.date(from: DateComponents(year: 2026, month: 3, day: 27, hour: 21)) ?? Date()

        return (0..<count).map { index in
            let createdAt = calendar.date(byAdding: .day, value: -index, to: anchorDate) ?? anchorDate
            let id = count - index

            return Memo(
                id: id,
                createdAt: createdAt,
                updatedAt: createdAt,
                tags: ["测试/分页"],
                content: "分页测试笔记 #\(id)"
            )
        }
    }
}

@MainActor
private final class WorkspaceViewModelPaginationTestService: WeimoServicing {
    private let memos: [Memo]
    private let searchDelay: Duration?

    private(set) var searchCallCount = 0

    init(memos: [Memo], searchDelay: Duration? = nil) {
        self.memos = memos
        self.searchDelay = searchDelay
    }

    func login(username: String, password: String) async throws {}

    func getCurrentUser() async throws -> UserView {
        UserView(username: "test", nickname: "Test User")
    }

    func getStats() async throws -> Stats {
        Stats(noteCount: memos.count, tagCount: 1, wordCount: memos.count, dailyNoteCount: [])
    }

    func getTagTree() async throws -> TagTree {
        TagTree(label: "root", tag: "", itemCount: memos.count, children: [])
    }

    func searchMemos(query: MemoSearchQuery, cursor: String?, pageSize: Int) async throws -> MemoSearchPage {
        searchCallCount += 1

        if let searchDelay {
            try? await Task.sleep(for: searchDelay)
        }

        let startIndex: Int
        if let cursor, let cursorID = Int(cursor) {
            startIndex = memos.firstIndex(where: { $0.id == cursorID }).map { $0 + 1 } ?? memos.count
        } else {
            startIndex = 0
        }

        let items = Array(memos.dropFirst(startIndex).prefix(pageSize))
        let hasMore = startIndex + items.count < memos.count
        return MemoSearchPage(
            items: items,
            nextCursor: hasMore ? items.last.map { String($0.id) } : nil,
            hasMore: hasMore,
            totalCount: memos.count
        )
    }

    func getMemos(ids: [MemoID]) async throws -> [Memo] {
        memos.filter { ids.contains($0.id) }
    }

    func createMemo(payload: MemoPayload) async throws -> MemoID {
        0
    }

    func updateMemo(id: MemoID, payload: MemoUpdatePayload) async throws -> MemoID {
        id
    }

    func deleteMemo(id: MemoID) async throws -> MemoID {
        id
    }
}
