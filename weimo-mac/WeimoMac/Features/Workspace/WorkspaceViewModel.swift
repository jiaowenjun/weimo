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

    var trimmedSearchText: String {
        searchText.trimmingCharacters(in: .whitespacesAndNewlines)
    }

    var hasActiveSearch: Bool {
        !trimmedSearchText.isEmpty
    }

    var hasActiveMemoFilters: Bool {
        hasActiveSearch || !selectedTag.isEmpty || !activeDateFilterLabel.isEmpty
    }

    var workspaceTitle: String {
        if hasActiveSearch {
            return "搜索结果"
        }

        if !selectedTag.isEmpty {
            return "#\(selectedTag)"
        }

        if !activeDateFilterLabel.isEmpty {
            return activeDateFilterLabel
        }

        return "所有手记"
    }

    var resultCountLabel: String {
        switch totalCount {
        case ..<1:
            return "暂无手记"
        case 1:
            return "1 篇手记"
        default:
            return "\(totalCount) 篇手记"
        }
    }

    var workspaceSubtitle: String {
        var segments = [resultCountLabel]

        if hasActiveSearch {
            segments.append("包含“\(trimmedSearchText)”")
        }

        if !selectedTag.isEmpty {
            segments.append("#\(selectedTag)")
        }

        if !activeDateFilterLabel.isEmpty {
            segments.append(activeDateFilterLabel)
        }

        if segments.count == 1 {
            segments.append("按时间倒序")
        }

        return segments.joined(separator: " · ")
    }

    var emptyStateTitle: String {
        hasActiveMemoFilters ? "没有筛选结果" : "暂无笔记"
    }

    var emptyStateDescription: String {
        hasActiveMemoFilters ? "换个条件试试。" : "写一条，或换个上下文。"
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
            let user = try await service.getCurrentUser()
            let stats = try await service.getStats()
            let tagTree = try await service.getTagTree()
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
                let stats = try await self.service.getStats()
                let tagTree = try await self.service.getTagTree()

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
    let titleText: String
    let summaryText: String
    let previewBlocks: [MarkdownBlock]

    var id: MemoID { memo.id }

    init(memo: Memo, maximumBlockCount: Int = 4) {
        self.memo = memo
        let parsedBlocks = MemoPreviewCache.shared.blocks(for: memo.content, maximumBlockCount: nil)
        let presentation = Self.presentation(for: memo, from: parsedBlocks)
        self.titleText = presentation.title
        self.summaryText = presentation.summary
        self.previewBlocks = Array(presentation.previewBlocks.prefix(maximumBlockCount))
    }

    static func makeAll(from memos: [Memo], maximumBlockCount: Int = 4) -> [MemoRenderModel] {
        memos.map { MemoRenderModel(memo: $0, maximumBlockCount: maximumBlockCount) }
    }

    private static func presentation(
        for memo: Memo,
        from blocks: [MarkdownBlock]
    ) -> (title: String, summary: String, previewBlocks: [MarkdownBlock]) {
        let contentBlocks = blocks.filter {
            if case .tagLine = $0 {
                return false
            }
            return true
        }

        guard !contentBlocks.isEmpty else {
            return ("空白手记", "", [])
        }

        if case let .heading(_, text) = contentBlocks[0] {
            let trimmedHeading = condensed(text)
            let summary = clipped(
                contentBlocks
                    .dropFirst()
                    .map(plainText(for:))
                    .filter { !$0.isEmpty }
                    .joined(separator: " "),
                limit: 180
            )
            return (
                title: trimmedHeading.isEmpty ? memo.summary : trimmedHeading,
                summary: summary,
                previewBlocks: Array(contentBlocks.dropFirst())
            )
        }

        let primaryText = contentBlocks
            .lazy
            .map(plainText(for:))
            .first(where: { !$0.isEmpty }) ?? memo.summary
        let title = titleCandidate(from: primaryText)

        var summarySegments = contentBlocks.map(plainText(for:)).filter { !$0.isEmpty }
        if let firstSegment = summarySegments.first {
            summarySegments[0] = stripLeadingTitle(title, from: firstSegment)
            if summarySegments[0].isEmpty {
                summarySegments.removeFirst()
            }
        }

        return (
            title: title,
            summary: clipped(summarySegments.joined(separator: " "), limit: 180),
            previewBlocks: contentBlocks
        )
    }

    private static func plainText(for block: MarkdownBlock) -> String {
        switch block {
        case let .heading(_, text), let .paragraph(text), let .blockquote(text):
            return condensed(text)
        case let .unorderedList(items):
            return condensed(items.joined(separator: " "))
        case let .orderedList(items):
            return condensed(items.map(\.text).joined(separator: " "))
        case let .taskList(items):
            return condensed(items.map(\.text).joined(separator: " "))
        case let .codeBlock(language, code):
            let languageLabel = language?.isEmpty == false ? "\(language!) 代码" : "代码片段"
            return condensed("\(languageLabel) \(code)")
        case let .table(headers, rows):
            let cells = headers + rows.flatMap { $0 }
            return condensed(cells.joined(separator: " "))
        case .tagLine, .thematicBreak:
            return ""
        }
    }

    private static func titleCandidate(from text: String) -> String {
        let condensedText = condensed(text)
        guard !condensedText.isEmpty else { return "空白手记" }

        let separators: Set<Character> = ["。", "！", "？", ".", "!", "?", "，", ",", "：", ":"]
        if let boundary = condensedText.firstIndex(where: { separators.contains($0) }) {
            let candidate = condensed(String(condensedText[..<boundary]))
            if candidate.count >= 6 {
                return clipped(candidate, limit: 26)
            }
        }

        return clipped(condensedText, limit: 26)
    }

    private static func stripLeadingTitle(_ title: String, from text: String) -> String {
        let condensedText = condensed(text)
        guard condensedText.hasPrefix(title) else {
            return condensedText
        }

        let remainder = condensedText.dropFirst(title.count)
        return trimmedSummaryPrefix(String(remainder))
    }

    private static func condensed(_ text: String) -> String {
        text
            .replacingOccurrences(of: "\n", with: " ")
            .split(whereSeparator: \.isWhitespace)
            .joined(separator: " ")
    }

    private static func trimmedSummaryPrefix(_ text: String) -> String {
        let trimmed = text.drop(while: {
            $0.isWhitespace || "。！？，,.:：;；、-—".contains($0)
        })
        return condensed(String(trimmed))
    }

    private static func clipped(_ text: String, limit: Int) -> String {
        let condensedText = condensed(text)
        guard condensedText.count > limit else { return condensedText }

        let endIndex = condensedText.index(condensedText.startIndex, offsetBy: limit)
        return condensedText[..<endIndex].trimmingCharacters(in: .whitespacesAndNewlines) + "…"
    }
}

final class MemoPreviewCache: @unchecked Sendable {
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

enum WorkspacePreviewState {
    case standard
    case filtered
    case empty
    case longList
}

extension WorkspaceViewModel {
    static func preview(state: WorkspacePreviewState) -> WorkspaceViewModel {
        let sessionStore = SessionStore(storage: InMemoryTokenStorage(token: "preview-token"))
        let service = MockWeimoService(
            sessionStore: sessionStore,
            startsAuthenticated: true,
            memoCount: state == .longList ? 24 : 12
        )
        let viewModel = WorkspaceViewModel(service: service, sessionStore: sessionStore)

        let sourceMemos = previewMemos(count: state == .longList ? 18 : 8)
        let visibleMemos: [Memo]

        switch state {
        case .standard:
            visibleMemos = sourceMemos
        case .filtered:
            viewModel.selectedTag = "项目/weimo/mac"
            viewModel.dateMode = .month
            viewModel.dateInput = "2026-03"
            visibleMemos = sourceMemos.filter { memo in
                memo.tags.contains(where: { $0 == "项目/weimo/mac" || $0.hasPrefix("项目/weimo/mac/") })
            }
        case .empty:
            visibleMemos = []
        case .longList:
            visibleMemos = sourceMemos
        }

        let statsSource = state == .empty ? [] : sourceMemos
        viewModel.currentUser = UserView(username: "preview", nickname: "预览用户")
        viewModel.stats = makePreviewStats(from: statsSource)
        viewModel.tagTree = makePreviewTagTree(from: statsSource)
        viewModel.memos = visibleMemos
        viewModel.memoRenderModels = MemoRenderModel.makeAll(
            from: visibleMemos,
            maximumBlockCount: viewModel.previewBlockCount
        )
        viewModel.totalCount = visibleMemos.count
        viewModel.hasMorePages = false
        viewModel.nextCursor = nil
        viewModel.hasLoadedOnce = true
        MemoPreviewCache.shared.preload(
            markdowns: visibleMemos.map(\.content),
            maximumBlockCount: viewModel.previewBlockCount
        )
        return viewModel
    }

    private static func previewMemos(count: Int) -> [Memo] {
        let calendar = Calendar(identifier: .gregorian)

        func makeDate(dayOffset: Int, hour: Int, minute: Int) -> Date {
            let base = calendar.date(from: DateComponents(year: 2026, month: 3, day: 27)) ?? Date()
            let shifted = calendar.date(byAdding: .day, value: -dayOffset, to: base) ?? base
            return calendar.date(
                bySettingHour: hour,
                minute: minute,
                second: 0,
                of: shifted
            ) ?? shifted
        }

        let seeds: [([String], String)] = [
            (
                ["项目/weimo/mac", "工作/规划/季度"],
                """
                # 工作台观察

                模仿 Journal 的关键不是堆毛玻璃，而是把结构压到足够安静。
                """
            ),
            (
                ["项目/weimo/mac", "工作/研发/SwiftUI"],
                """
                让卡片只承接标题、摘要和日期，滚动性能会更稳，阅读节奏也会更轻。
                """
            ),
            (
                ["项目/weimo/设计", "工作/规划/周会"],
                """
                ## 侧栏方向

                - 保留热力图
                - 导航分组更克制
                - 设置入口放到底部
                """
            ),
            (
                ["生活/灵感", "生活/阅读"],
                """
                读一本真正喜欢的书时，句子像在体内慢慢落座，最后变成一种安静的秩序。
                """
            ),
            (
                ["学习/SwiftUI", "学习/SwiftUI/性能"],
                """
                `LazyVStack` 配合稳定 identity，比在复杂卡片列表上直接套实时 glass 更合适。
                """
            ),
            (
                ["项目/weimo/mac", "工作/研发/Bugfix"],
                """
                > 先把标题栏、侧栏和列表壳层拆开，再看每个局部的视觉细节。
                """
            ),
            (
                ["生活/回顾", "生活/回顾/周末"],
                """
                周末傍晚去散步，风从河面吹过来，脑子里那些没整理完的事情也慢慢安静了。
                """
            ),
            (
                ["项目/weimo/交互", "工作/规划"],
                """
                这版先不做详情页，卡片本身就该承担浏览职责，编辑继续走 sheet。
                """
            ),
        ]

        return (0..<count).map { index in
            let seed = seeds[index % seeds.count]
            let createdAt = makeDate(dayOffset: index / 2, hour: 9 + (index % 5), minute: (index % 4) * 10)
            return Memo(
                id: 100 + index,
                createdAt: createdAt,
                updatedAt: createdAt,
                tags: seed.0,
                content: seed.1
            )
        }
    }

    private static func makePreviewStats(from memos: [Memo]) -> Stats {
        let uniqueTags = Set(memos.flatMap(\.tags))
        let dailyCounts = Dictionary(grouping: memos) { memo in
            let components = Calendar(identifier: .gregorian).dateComponents([.year, .month, .day], from: memo.createdAt)
            let year = components.year ?? 2026
            let month = components.month ?? 1
            let day = components.day ?? 1
            return (year * 10000) + (month * 100) + day
        }
        .map { dateValue, memos in
            DailyNoteCountEntry(dateValue: dateValue, count: memos.count)
        }
        .sorted { $0.dateValue < $1.dateValue }

        return Stats(
            noteCount: memos.count,
            tagCount: uniqueTags.count,
            wordCount: memos.reduce(0) { $0 + $1.content.count },
            dailyNoteCount: dailyCounts
        )
    }

    private static func makePreviewTagTree(from memos: [Memo]) -> TagTree {
        var root = WorkspacePreviewTagNode(label: "root", tag: "")
        for memo in memos {
            for tag in memo.tags {
                root.insert(path: tag.split(separator: "/").map(String.init))
            }
        }
        return root.asTree()
    }
}

private struct WorkspacePreviewTagNode {
    var label: String
    var tag: String
    var itemCount = 0
    var children: [String: WorkspacePreviewTagNode] = [:]

    mutating func insert(path: [String]) {
        guard let head = path.first else {
            itemCount += 1
            return
        }

        var child = children[head] ?? WorkspacePreviewTagNode(
            label: head,
            tag: tag.isEmpty ? head : "\(tag)/\(head)"
        )
        child.insert(path: Array(path.dropFirst()))
        children[head] = child
        itemCount += 1
    }

    func asTree() -> TagTree {
        TagTree(
            label: label,
            tag: tag,
            itemCount: itemCount,
            children: children.values.sorted { $0.tag < $1.tag }.map { $0.asTree() }
        )
    }
}
