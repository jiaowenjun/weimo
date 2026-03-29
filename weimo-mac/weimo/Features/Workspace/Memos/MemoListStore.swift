import Foundation
import Observation

@MainActor
@Observable
final class MemoListStore {
    private static let pageSize = 8
    private static let searchDebounceNanoseconds: UInt64 = 300_000_000

    private(set) var memos: [ReadingMemo] = []
    private(set) var isLoadingFirstPage = false
    private(set) var isLoadingMore = false
    private(set) var firstPageError: AppError?
    private(set) var loadMoreError: AppError?
    private(set) var nextCursor: String?

    @ObservationIgnored private let memoService: any MemoService
    @ObservationIgnored private var requestGeneration = 0
    @ObservationIgnored private var currentTag = ""
    @ObservationIgnored private var currentSearchText = ""
    @ObservationIgnored private var searchDebounceTask: Task<Void, Never>?

    init(memoService: any MemoService) {
        self.memoService = memoService
    }

    var hasMore: Bool { nextCursor != nil }

    func updateTag(_ tag: String) {
        let normalized = tag.trimmingCharacters(in: .whitespacesAndNewlines)
        guard currentTag != normalized else { return }
        currentTag = normalized
        searchDebounceTask?.cancel()
        Task { await loadFirstPage() }
    }

    func updateSearch(_ text: String) {
        currentSearchText = text.trimmingCharacters(in: .whitespacesAndNewlines)
        searchDebounceTask?.cancel()
        searchDebounceTask = Task {
            try? await Task.sleep(nanoseconds: Self.searchDebounceNanoseconds)
            guard !Task.isCancelled else { return }
            await loadFirstPage()
        }
    }

    func loadFirstPage() async {
        let gen = beginRequest()
        resetPagination()

        isLoadingFirstPage = true
        firstPageError = nil

        let tag = currentTag.isEmpty ? nil : currentTag
        let textFilter: MemoTextFilter? = currentSearchText.isEmpty
            ? nil
            : MemoTextFilter(contains: currentSearchText)

        do {
            let page = try await memoService.search(
                MemoSearchRequestDTO(pageSize: Self.pageSize, tag: tag, cursor: nil, text: textFilter)
            )
            guard isCurrentRequest(gen) else { return }
            memos = page.items.map(ReadingMemo.init(dto:))
            nextCursor = page.nextCursor
        } catch {
            guard isCurrentRequest(gen) else { return }
            memos = []
            nextCursor = nil
            firstPageError = AppError(from: error, fallback: "笔记加载失败")
        }

        guard isCurrentRequest(gen) else { return }
        isLoadingFirstPage = false
    }

    func loadMore() async {
        guard !isLoadingFirstPage, !isLoadingMore, loadMoreError == nil,
              let cursor = nextCursor else { return }

        let gen = requestGeneration
        isLoadingMore = true

        let tag = currentTag.isEmpty ? nil : currentTag
        let textFilter: MemoTextFilter? = currentSearchText.isEmpty
            ? nil
            : MemoTextFilter(contains: currentSearchText)

        do {
            let page = try await memoService.search(
                MemoSearchRequestDTO(pageSize: Self.pageSize, tag: tag, cursor: cursor, text: textFilter)
            )
            guard isCurrentRequest(gen) else { return }
            memos.append(contentsOf: page.items.map(ReadingMemo.init(dto:)))
            nextCursor = page.nextCursor
            loadMoreError = nil
        } catch {
            guard isCurrentRequest(gen) else { return }
            loadMoreError = AppError(from: error, fallback: "加载更多失败")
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
        nextCursor = nil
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
        nextCursor = nil
        isLoadingMore = false
        loadMoreError = nil
    }

    private func isCurrentRequest(_ gen: Int) -> Bool {
        requestGeneration == gen
    }
}
