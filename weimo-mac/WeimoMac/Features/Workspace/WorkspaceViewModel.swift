import Foundation
import os.signpost

@MainActor
final class WorkspaceViewModel: ObservableObject {
    @Published private(set) var currentUser: UserView?
    @Published private(set) var stats: Stats?
    @Published private(set) var tagTree: TagTree?
    @Published private(set) var memos: [Memo] = []
    @Published private(set) var memoRenderModels: [MemoRenderModel] = []
    @Published private(set) var isLoading = false
    @Published private(set) var isLoadingMore = false
    @Published private(set) var isSaving = false
    @Published var errorMessage: String?
    @Published var selectedTag = ""
    @Published var searchText = ""
    @Published var dateMode: MemoDateFilterMode = .day
    @Published var dateInput = ""
    @Published var editorDraft: MemoEditorDraft?
    @Published var deleteCandidate: Memo?
    @Published var expandedSidebarTags: Set<String> = []

    let service: any WeimoServicing
    private let sessionStore: SessionStore
    private let pageSize = 20
    private let loadMorePrefetchThreshold = 3
    private let previewBlockCount = 4

    private var nextCursor: String?
    private var totalCount = 0
    private var hasMorePages = false
    private var hasLoadedOnce = false
    private var filterRefreshTask: Task<Void, Never>?
    private var filterRefreshGeneration = 0
    private var sidebarRefreshTask: Task<Void, Never>?

    private static let performanceLog = OSLog(subsystem: "com.weimo.mac", category: .pointsOfInterest)

    init(service: any WeimoServicing, sessionStore: SessionStore) {
        self.service = service
        self.sessionStore = sessionStore
    }

    var hasMore: Bool {
        hasMorePages
    }

    var activeDateFilterLabel: String {
        MemoDateFilter.build(mode: dateMode, value: dateInput)?.label ?? ""
    }

    var activeHeatmapDate: String {
        MemoDateFilter.build(mode: dateMode, value: dateInput)?.exactDayString ?? ""
    }

    func loadIfNeeded() async {
        guard !hasLoadedOnce else { return }
        hasLoadedOnce = true
        await reloadWorkspace()
    }

    func reloadWorkspace() async {
        filterRefreshTask?.cancel()
        sidebarRefreshTask?.cancel()
        filterRefreshGeneration += 1
        isLoading = true
        defer { isLoading = false }

        do {
            errorMessage = nil
            async let loadedUser = service.getCurrentUser()
            async let loadedStats = service.getStats()
            async let loadedTagTree = service.getTagTree()

            let (user, stats, tagTree) = try await (loadedUser, loadedStats, loadedTagTree)
            currentUser = user
            self.stats = stats
            self.tagTree = tagTree
            syncExpandedSidebarTags(for: tagTree)

            try await loadFirstPage()
        } catch {
            handle(error)
        }
    }

    func loadMore() async {
        guard !isLoadingMore, hasMore else { return }

        do {
            try await loadNextPage(reset: false)
        } catch {
            handle(error)
        }
    }

    func loadMoreIfNeeded(currentMemoID: MemoID) async {
        guard hasMorePages, !isLoadingMore else { return }

        let prefetchCandidates = memos.suffix(loadMorePrefetchThreshold)
        guard prefetchCandidates.contains(where: { $0.id == currentMemoID }) else { return }

        os_signpost(.event, log: Self.performanceLog, name: "MemoFeedPrefetch")
        await loadMore()
    }

    func openNewMemo() {
        editorDraft = MemoEditorDraft(mode: .create, initialMarkdown: "")
    }

    func openEditor(for memo: Memo) {
        editorDraft = MemoEditorDraft(
            mode: .edit(memo),
            initialMarkdown: MemoContent.appendTags(content: memo.content, tags: memo.tags)
        )
    }

    func saveDraft(_ draft: MemoEditorDraft, markdown: String) async {
        isSaving = true
        defer { isSaving = false }

        do {
            errorMessage = nil
            switch draft.mode {
            case .create:
                _ = try await service.createMemo(payload: MemoContent.parseEditorContent(markdown))
            case let .edit(memo):
                let payload = MemoContent.updatePayload(from: markdown)
                _ = try await service.updateMemo(id: memo.id, payload: payload)
                applyLocalUpdatedMemo(
                    id: memo.id,
                    content: payload.content ?? memo.content,
                    tags: payload.tags ?? memo.tags
                )
            }
            editorDraft = nil
            await refreshAfterMutation()
        } catch {
            handle(error)
        }
    }

    func deleteMemo(_ memo: Memo) async {
        isSaving = true
        defer { isSaving = false }

        do {
            errorMessage = nil
            _ = try await service.deleteMemo(id: memo.id)
            deleteCandidate = nil
            removeMemoLocally(id: memo.id)
            await refreshAfterMutation()
        } catch {
            handle(error)
        }
    }

    func logout() {
        sessionStore.clear()
    }

    func selectTag(_ tag: String) {
        guard selectedTag != tag else { return }
        selectedTag = tag
        revealSelectedTagInSidebar(tag)
        os_signpost(.event, log: Self.performanceLog, name: "SelectTag")
        scheduleFilterRefresh()
    }

    func clearSelectedTag() {
        selectTag("")
    }

    func selectHeatmapDay(_ day: String) {
        let shouldRefresh = dateMode != .day || dateInput != day
        dateMode = .day
        dateInput = day

        guard shouldRefresh else { return }
        scheduleFilterRefresh()
    }

    func selectToday() {
        selectHeatmapDay(Self.isoFormatter.string(from: Date()))
    }

    func updateSearchText(_ value: String) {
        guard searchText != value else { return }
        searchText = value
        scheduleFilterRefresh(debounce: .milliseconds(250))
    }

    func updateDateMode(_ value: MemoDateFilterMode) {
        let adaptedValue = MemoDateFilter.adapt(value: dateInput, to: value)
        guard dateMode != value || dateInput != adaptedValue else { return }

        dateInput = adaptedValue
        dateMode = value
        scheduleFilterRefresh()
    }

    func updateDateInput(_ value: String) {
        guard dateInput != value else { return }
        dateInput = value
        scheduleFilterRefresh()
    }

    func clearDateFilter() {
        guard !dateInput.isEmpty else { return }
        dateInput = ""
        scheduleFilterRefresh()
    }

    func syncExpandedSidebarTags(for tagTree: TagTree?) {
        guard let tagTree else {
            expandedSidebarTags = []
            return
        }

        let index = TagTreeIndex(root: tagTree)
        let preserved = Set(expandedSidebarTags.filter(index.contains))
        expandedSidebarTags = index.expandedTags(revealing: selectedTag, from: preserved)
    }

    func revealSelectedTagInSidebar(_ tag: String) {
        guard let tagTree, !tag.isEmpty else { return }

        let index = TagTreeIndex(root: tagTree)
        expandedSidebarTags = index.expandedTags(revealing: tag, from: expandedSidebarTags)
    }

    private func scheduleFilterRefresh(debounce: Duration? = nil) {
        filterRefreshTask?.cancel()
        filterRefreshGeneration += 1
        let generation = filterRefreshGeneration

        filterRefreshTask = Task { [weak self] in
            guard let self else { return }

            if let debounce {
                try? await Task.sleep(for: debounce)
            }

            guard !Task.isCancelled else { return }
            await self.performFilterRefresh(generation: generation)

            if generation == self.filterRefreshGeneration {
                self.filterRefreshTask = nil
            }
        }
    }

    private func performFilterRefresh(generation: Int) async {
        let signpostID = OSSignpostID(log: Self.performanceLog)
        os_signpost(.begin, log: Self.performanceLog, name: "FilterRefresh", signpostID: signpostID)
        defer {
            os_signpost(.end, log: Self.performanceLog, name: "FilterRefresh", signpostID: signpostID)
        }

        do {
            errorMessage = nil
            let page = try await loadFirstPage(query: makeQuery())

            guard !Task.isCancelled, generation == filterRefreshGeneration else { return }
            applyFirstPage(page)
        } catch is CancellationError {
            return
        } catch {
            guard generation == filterRefreshGeneration else { return }
            handle(error)
        }
    }

    private func loadFirstPage() async throws {
        let page = try await loadFirstPage(query: makeQuery())
        applyFirstPage(page)
    }

    private func loadFirstPage(query: MemoSearchQuery) async throws -> MemoSearchPage {
        try await service.searchMemos(query: query, cursor: nil, pageSize: pageSize)
    }

    private func applyFirstPage(_ page: MemoSearchPage) {
        memos = page.items
        memoRenderModels = MemoRenderModel.makeAll(from: page.items, maximumBlockCount: previewBlockCount)
        MemoPreviewCache.shared.preload(
            markdowns: page.items.map(\.content),
            maximumBlockCount: previewBlockCount
        )
        nextCursor = page.nextCursor
        totalCount = page.totalCount
        hasMorePages = page.hasMore
    }

    private func appendPage(_ page: MemoSearchPage) {
        memos.append(contentsOf: page.items)
        memoRenderModels.append(
            contentsOf: MemoRenderModel.makeAll(
                from: page.items,
                maximumBlockCount: previewBlockCount
            )
        )
        MemoPreviewCache.shared.preload(
            markdowns: page.items.map(\.content),
            maximumBlockCount: previewBlockCount
        )
        nextCursor = page.nextCursor
        totalCount = page.totalCount
        hasMorePages = page.hasMore
    }

    private func loadNextPage(reset: Bool) async throws {
        if reset {
            try await loadFirstPage()
            return
        }

        guard hasMorePages, let cursor = nextCursor else { return }
        isLoadingMore = true
        defer { isLoadingMore = false }

        let page = try await service.searchMemos(
            query: makeQuery(),
            cursor: cursor,
            pageSize: pageSize
        )
        appendPage(page)
    }

    private func refreshAfterMutation() async {
        await refreshMemoListOnly()
        refreshSidebarDataInBackground()
    }

    private func refreshMemoListOnly() async {
        do {
            let page = try await loadFirstPage(query: makeQuery())
            applyFirstPage(page)
        } catch {
            handle(error)
        }
    }

    private func refreshSidebarDataInBackground() {
        sidebarRefreshTask?.cancel()
        sidebarRefreshTask = Task { [weak self] in
            guard let self else { return }

            do {
                async let refreshedStats = self.service.getStats()
                async let refreshedTagTree = self.service.getTagTree()
                let (stats, tagTree) = try await (refreshedStats, refreshedTagTree)

                guard !Task.isCancelled else { return }
                self.stats = stats
                self.tagTree = tagTree
                self.syncExpandedSidebarTags(for: tagTree)
            } catch {
                guard !Task.isCancelled else { return }
                self.handle(error)
            }
        }
    }

    private func applyLocalUpdatedMemo(id: MemoID, content: String, tags: [String]) {
        guard let index = memos.firstIndex(where: { $0.id == id }) else { return }

        let current = memos[index]
        let updated = Memo(
            id: current.id,
            createdAt: current.createdAt,
            updatedAt: Date(),
            tags: tags,
            content: content
        )

        memos[index] = updated
        memoRenderModels[index] = MemoRenderModel(memo: updated, maximumBlockCount: previewBlockCount)
    }

    private func removeMemoLocally(id: MemoID) {
        memos.removeAll { $0.id == id }
        memoRenderModels.removeAll { $0.id == id }
    }

    private func makeQuery() -> MemoSearchQuery {
        let trimmedSearch = searchText.trimmingCharacters(in: .whitespacesAndNewlines)
        let dateFilter = MemoDateFilter.build(mode: dateMode, value: dateInput)
        return MemoSearchQuery(
            tag: selectedTag.isEmpty ? nil : selectedTag,
            createdAt: dateFilter,
            text: trimmedSearch.isEmpty ? nil : MemoTextFilter(contains: trimmedSearch)
        )
    }

    private func handle(_ error: Error) {
        errorMessage = (error as? LocalizedError)?.errorDescription ?? error.localizedDescription
    }

    private static let isoFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter
    }()
}

struct MemoEditorDraft: Identifiable {
    enum Mode {
        case create
        case edit(Memo)
    }

    let id = UUID()
    let mode: Mode
    let initialMarkdown: String

    var title: String {
        switch mode {
        case .create:
            return "新建笔记"
        case .edit:
            return "编辑笔记"
        }
    }

    var saveLabel: String {
        switch mode {
        case .create:
            return "发送"
        case .edit:
            return "保存"
        }
    }
}

struct MemoRenderModel: Identifiable, Equatable {
    let memo: Memo
    let previewBlocks: [MarkdownBlock]

    var id: MemoID { memo.id }

    init(memo: Memo, maximumBlockCount: Int = 4) {
        self.memo = memo
        self.previewBlocks = MemoPreviewCache.shared.blocks(
            for: memo.content,
            maximumBlockCount: maximumBlockCount
        )
    }

    static func makeAll(from memos: [Memo], maximumBlockCount: Int = 4) -> [MemoRenderModel] {
        memos.map { MemoRenderModel(memo: $0, maximumBlockCount: maximumBlockCount) }
    }
}

final class MemoPreviewCache {
    static let shared = MemoPreviewCache()

    private let lock = NSLock()
    private var blockCache: [String: [MarkdownBlock]] = [:]
    private var inlineCache: [String: AttributedString] = [:]
    private var previewCache: [String: AttributedString] = [:]

    private init() {}

    func blocks(for markdown: String, maximumBlockCount: Int?) -> [MarkdownBlock] {
        let key = cacheKey(markdown: markdown, maximumBlockCount: maximumBlockCount)
        if let cached = readBlockCache(for: key) {
            return cached
        }

        let parsedBlocks = MemoContent.blocks(for: markdown)
        let rendered = maximumBlockCount.map { Array(parsedBlocks.prefix($0)) } ?? parsedBlocks
        writeBlockCache(rendered, for: key)
        return rendered
    }

    func inlineAttributedString(for markdown: String) -> AttributedString {
        if let cached = readInlineCache(for: markdown) {
            return cached
        }

        let attributed = MemoContent.inlineAttributedString(for: markdown)
        writeInlineCache(attributed, for: markdown)
        return attributed
    }

    func previewAttributedString(for markdown: String) -> AttributedString {
        if let cached = readPreviewCache(for: markdown) {
            return cached
        }

        let attributed = MemoContent.previewAttributedString(for: markdown)
        writePreviewCache(attributed, for: markdown)
        return attributed
    }

    func preload(markdowns: [String], maximumBlockCount: Int? = 4) {
        let unique = Array(Set(markdowns))
        guard !unique.isEmpty else { return }

        DispatchQueue.global(qos: .userInitiated).async {
            for markdown in unique {
                _ = self.blocks(for: markdown, maximumBlockCount: maximumBlockCount)
            }
        }
    }

    private func cacheKey(markdown: String, maximumBlockCount: Int?) -> String {
        if let maximumBlockCount {
            return "blocks:\(maximumBlockCount):\(markdown)"
        }
        return "blocks:all:\(markdown)"
    }

    private func readBlockCache(for key: String) -> [MarkdownBlock]? {
        lock.lock()
        defer { lock.unlock() }
        return blockCache[key]
    }

    private func writeBlockCache(_ value: [MarkdownBlock], for key: String) {
        lock.lock()
        blockCache[key] = value
        lock.unlock()
    }

    private func readInlineCache(for key: String) -> AttributedString? {
        lock.lock()
        defer { lock.unlock() }
        return inlineCache[key]
    }

    private func writeInlineCache(_ value: AttributedString, for key: String) {
        lock.lock()
        inlineCache[key] = value
        lock.unlock()
    }

    private func readPreviewCache(for key: String) -> AttributedString? {
        lock.lock()
        defer { lock.unlock() }
        return previewCache[key]
    }

    private func writePreviewCache(_ value: AttributedString, for key: String) {
        lock.lock()
        previewCache[key] = value
        lock.unlock()
    }
}
