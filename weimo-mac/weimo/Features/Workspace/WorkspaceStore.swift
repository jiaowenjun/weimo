import Foundation
import Observation

@MainActor
@Observable
final class WorkspaceStore {
    var searchText = "" {
        didSet {
            memoListStore.updateSearch(searchText)
        }
    }
    private(set) var dateFilterMode: MemoDateFilterMode = .day
    private(set) var dateFilterValue = ""
    private(set) var stats: Loadable<WorkspaceStats> = .idle
    private(set) var memoEditor: MemoEditorStore?
    private(set) var deletingMemoID: Int?
    private(set) var deleteError: AppError?

    let tagSidebarStore: TagSidebarStore
    let memoListStore: MemoListStore

    @ObservationIgnored private let memoService: any MemoService
    @ObservationIgnored private let userService: any UserService
    @ObservationIgnored private let preferences: WorkspacePreferences
    @ObservationIgnored private let onUnauthorized: @MainActor @Sendable () async -> Void

    init(
        tagService: any TagService,
        memoService: any MemoService,
        userService: any UserService,
        preferences: WorkspacePreferences,
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void
    ) {
        self.memoService = memoService
        self.userService = userService
        self.preferences = preferences
        self.onUnauthorized = onUnauthorized

        let memoListStore = MemoListStore(
            memoService: memoService,
            onUnauthorized: onUnauthorized
        )
        self.memoListStore = memoListStore
        self.tagSidebarStore = TagSidebarStore(
            tagService: tagService,
            onSelectionChange: { selectedTag in
                memoListStore.updateTag(selectedTag)
            },
            onUnauthorized: onUnauthorized
        )
    }

    var isPresentingEditor: Bool {
        memoEditor != nil
    }

    var activeDateFilter: MemoDateFilter? {
        MemoDateFilter.parse(mode: dateFilterMode, input: dateFilterValue)
    }

    var dateFilterLabel: String? {
        activeDateFilter?.label
    }

    var activeHeatmapDate: String {
        activeDateFilter?.dayInputValue ?? ""
    }

    var hasActiveFilters: Bool {
        !tagSidebarStore.selectedTag.isEmpty ||
        !searchText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ||
        activeDateFilter != nil
    }

    func loadInitialData() async {
        async let tags: Void = tagSidebarStore.loadTagTree()
        async let memos: Void = memoListStore.loadFirstPage()
        async let stats: Void = loadStats()
        await tags
        await memos
        await stats
    }

    func beginComposing() {
        let initialTags: [String]
        if preferences.composeWithSelectedTag, !tagSidebarStore.selectedTag.isEmpty {
            initialTags = [tagSidebarStore.selectedTag]
        } else {
            initialTags = []
        }

        memoEditor = MemoEditorStore(
            memoService: memoService,
            initialTags: initialTags,
            onUnauthorized: onUnauthorized
        )
    }

    func beginEditing(_ memo: ReadingMemo) {
        memoEditor = MemoEditorStore(
            memoService: memoService,
            memoID: memo.id,
            initialContent: memo.content,
            initialTags: memo.tags,
            onUnauthorized: onUnauthorized
        )
    }

    func dismissEditor() {
        memoEditor = nil
    }

    func clearDeleteError() {
        deleteError = nil
    }

    func updateDateMode(_ mode: MemoDateFilterMode) {
        guard dateFilterMode != mode else { return }
        dateFilterMode = mode
        dateFilterValue = MemoDateFilter.adaptInputValue(dateFilterValue, to: mode)
        memoListStore.updateDateFilter(activeDateFilter)
    }

    func updateDateValue(_ value: String) {
        guard dateFilterValue != value else { return }
        dateFilterValue = value
        memoListStore.updateDateFilter(activeDateFilter)
    }

    func applyTodayFilter() {
        dateFilterMode = .day
        dateFilterValue = MemoDateFilter.todayInputValue()
        memoListStore.updateDateFilter(activeDateFilter)
    }

    func applyCurrentMonthFilter() {
        dateFilterMode = .month
        dateFilterValue = MemoDateFilter.currentMonthInputValue()
        memoListStore.updateDateFilter(activeDateFilter)
    }

    func applyCurrentYearFilter() {
        dateFilterMode = .year
        dateFilterValue = MemoDateFilter.currentYearInputValue()
        memoListStore.updateDateFilter(activeDateFilter)
    }

    func selectStatsDate(_ value: String) {
        dateFilterMode = .day
        dateFilterValue = value
        memoListStore.updateDateFilter(activeDateFilter)
    }

    func clearDateFilter() {
        guard !dateFilterValue.isEmpty else { return }
        dateFilterValue = ""
        memoListStore.updateDateFilter(nil)
    }

    func clearAllFilters() {
        tagSidebarStore.selectTag("")
        searchText = ""
        clearDateFilter()
    }

    func retryLoadStats() async {
        await loadStats()
    }

    func renameTag(oldTag: String, newTag: String) async {
        let renamed = await tagSidebarStore.renameTag(oldTag: oldTag, newTag: newTag)
        guard renamed else { return }

        async let memos: Void = memoListStore.loadFirstPage()
        async let stats: Void = loadStats()
        await memos
        await stats
    }

    func deleteMemo(_ memo: ReadingMemo) async {
        guard deletingMemoID != memo.id else { return }

        deletingMemoID = memo.id
        deleteError = nil
        defer { deletingMemoID = nil }

        do {
            _ = try await memoService.delete(id: memo.id)

            if memoEditor?.memoID == memo.id {
                memoEditor = nil
            }

            async let memos: Void = memoListStore.loadFirstPage()
            async let stats: Void = loadStats()
            await memos
            await stats
        } catch {
            let appError = AppError(from: error, fallback: "删除失败")
            if appError == .unauthorized {
                await onUnauthorized()
            }
            deleteError = appError
        }
    }

    func handleSaveCompleted() async {
        memoEditor = nil
        async let memos: Void = memoListStore.loadFirstPage()
        async let stats: Void = loadStats()
        await memos
        await stats
    }

    private func loadStats() async {
        if case .idle = stats {
            stats = .loading
        } else if case .failed = stats {
            stats = .loading
        }

        do {
            let loadedStats = try await userService.fetchStats()
            stats = .loaded(loadedStats)
        } catch {
            let appError = AppError(from: error, fallback: "统计信息加载失败")
            if appError == .unauthorized {
                await onUnauthorized()
            }
            stats = .failed(appError)
        }
    }
}
