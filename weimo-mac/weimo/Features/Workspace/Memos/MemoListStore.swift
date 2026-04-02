import Foundation
import Observation

@MainActor
@Observable
final class MemoListStore {
    private static let searchDebounceNanoseconds: UInt64 = 300_000_000

    private(set) var query = MemoQuery()
    private(set) var memos: [ReadingMemo] = []
    private(set) var isLoadingFirstPage = false
    private(set) var isLoadingMore = false
    private(set) var firstPageError: AppError?
    private(set) var loadMoreError: AppError?

    @ObservationIgnored private let memoService: any MemoService
    @ObservationIgnored private let onUnauthorized: @MainActor @Sendable () async -> Void
    @ObservationIgnored private var requestGeneration = 0
    @ObservationIgnored private var searchDebounceTask: Task<Void, Never>?

    init(
        memoService: any MemoService,
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void = {}
    ) {
        self.memoService = memoService
        self.onUnauthorized = onUnauthorized
    }

    var hasMore: Bool { query.cursor != nil }

    var nextCursor: String? { query.cursor }

    func updateTag(_ tag: String) {
        let normalized = MemoQuery.normalizedTag(from: tag) ?? ""
        guard query.selectedTag != normalized else { return }
        query.selectedTag = normalized
        query.cursor = nil
        searchDebounceTask?.cancel()
        Task { await loadFirstPage() }
    }

    func updateSearch(_ text: String) {
        let normalized = MemoQuery.normalizedSearchText(from: text) ?? ""
        guard query.searchText != normalized else { return }
        query.searchText = normalized
        query.cursor = nil
        searchDebounceTask?.cancel()
        searchDebounceTask = Task {
            try? await Task.sleep(nanoseconds: Self.searchDebounceNanoseconds)
            guard !Task.isCancelled else { return }
            await loadFirstPage()
        }
    }

    func updateDateFilter(_ filter: MemoDateFilter?) {
        guard query.dateFilter != filter else { return }
        query.dateFilter = filter
        query.cursor = nil
        searchDebounceTask?.cancel()
        Task {
            await loadFirstPage()
        }
    }

    func loadFirstPage() async {
        let gen = beginRequest()
        query = query.firstPage
        resetPagination()

        isLoadingFirstPage = true
        firstPageError = nil

        do {
            let page = try await memoService.search(query.request)
            guard isCurrentRequest(gen) else { return }
            memos = page.items.map(ReadingMemo.init(dto:))
            query.cursor = page.nextCursor
        } catch {
            guard isCurrentRequest(gen) else { return }
            memos = []
            query.cursor = nil
            firstPageError = await appError(from: error, fallback: "笔记加载失败")
        }

        guard isCurrentRequest(gen) else { return }
        isLoadingFirstPage = false
    }

    func loadMore() async {
        guard !isLoadingFirstPage, !isLoadingMore, loadMoreError == nil,
              let cursor = query.cursor else { return }

        let gen = requestGeneration
        isLoadingMore = true

        do {
            let page = try await memoService.search(query.nextPage(cursor: cursor).request)
            guard isCurrentRequest(gen) else { return }
            memos.append(contentsOf: page.items.map(ReadingMemo.init(dto:)))
            query.cursor = page.nextCursor
            loadMoreError = nil
        } catch {
            guard isCurrentRequest(gen) else { return }
            loadMoreError = await appError(from: error, fallback: "加载更多失败")
        }

        guard isCurrentRequest(gen) else { return }
        isLoadingMore = false
    }

    func retryLoadMore() async {
        loadMoreError = nil
        await loadMore()
    }

    func invalidate() {
        requestGeneration += 1
        memos = []
        query.cursor = nil
        isLoadingFirstPage = false
        isLoadingMore = false
        firstPageError = nil
        loadMoreError = nil
        searchDebounceTask?.cancel()
    }

    private func beginRequest() -> Int {
        requestGeneration += 1
        return requestGeneration
    }

    private func resetPagination() {
        query.cursor = nil
        isLoadingMore = false
        loadMoreError = nil
    }

    private func isCurrentRequest(_ gen: Int) -> Bool {
        requestGeneration == gen
    }

    private func appError(from error: Error, fallback: String) async -> AppError {
        let appError = AppError(from: error, fallback: fallback)
        if appError == .unauthorized {
            await onUnauthorized()
        }
        return appError
    }
}
