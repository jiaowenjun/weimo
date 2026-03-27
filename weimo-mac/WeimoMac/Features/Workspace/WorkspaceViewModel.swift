import Foundation

@MainActor
final class WorkspaceViewModel: ObservableObject {
    @Published private(set) var currentUser: UserView?
    @Published private(set) var stats: Stats?
    @Published private(set) var tagTree: TagTree?
    @Published private(set) var memos: [Memo] = []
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

    let service: any WeimoServicing
    private let sessionStore: SessionStore
    private let pageSize = 20
    private let loadMorePrefetchThreshold = 3

    private var nextCursor: String?
    private var totalCount = 0
    private var hasMorePages = false
    private var hasLoadedOnce = false
    private var filterRefreshTask: Task<Void, Never>?
    private var filterRefreshGeneration = 0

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
        filterRefreshGeneration += 1
        isLoading = true
        defer { isLoading = false }

        do {
            errorMessage = nil
            currentUser = try await service.getCurrentUser()
            stats = try await service.getStats()
            tagTree = try await service.getTagTree()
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
                _ = try await service.updateMemo(
                    id: memo.id,
                    payload: MemoContent.updatePayload(from: markdown)
                )
            }
            editorDraft = nil
            await reloadWorkspace()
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
            await reloadWorkspace()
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
        memos.append(contentsOf: page.items)
        nextCursor = page.nextCursor
        totalCount = page.totalCount
        hasMorePages = page.hasMore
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
            return "创建"
        case .edit:
            return "保存"
        }
    }
}
