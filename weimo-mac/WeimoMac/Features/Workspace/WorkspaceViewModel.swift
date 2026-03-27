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

    private var nextCursor: String?
    private var totalCount = 0
    private var hasMorePages = false
    private var hasLoadedOnce = false
    private var searchTask: Task<Void, Never>?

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
        selectedTag = tag
        Task { await refreshMemosForFilters() }
    }

    func clearSelectedTag() {
        selectTag("")
    }

    func selectHeatmapDay(_ day: String) {
        dateMode = .day
        dateInput = day
        Task { await refreshMemosForFilters() }
    }

    func selectToday() {
        dateMode = .day
        dateInput = Self.isoFormatter.string(from: Date())
        Task { await refreshMemosForFilters() }
    }

    func updateSearchText(_ value: String) {
        searchText = value
        searchTask?.cancel()
        searchTask = Task {
            try? await Task.sleep(for: .milliseconds(250))
            guard !Task.isCancelled else { return }
            await refreshMemosForFilters()
        }
    }

    func updateDateMode(_ value: MemoDateFilterMode) {
        dateInput = MemoDateFilter.adapt(value: dateInput, to: value)
        dateMode = value
        Task { await refreshMemosForFilters() }
    }

    func updateDateInput(_ value: String) {
        dateInput = value
        Task { await refreshMemosForFilters() }
    }

    func clearDateFilter() {
        dateInput = ""
        Task { await refreshMemosForFilters() }
    }

    private func refreshMemosForFilters() async {
        do {
            errorMessage = nil
            try await loadFirstPage()
        } catch {
            handle(error)
        }
    }

    private func loadFirstPage() async throws {
        let page = try await service.searchMemos(query: makeQuery(), cursor: nil, pageSize: pageSize)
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
