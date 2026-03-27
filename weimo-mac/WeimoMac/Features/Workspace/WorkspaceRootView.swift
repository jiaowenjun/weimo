import SwiftUI
import os.signpost

struct WorkspaceRootView: View {
    @StateObject private var viewModel: WorkspaceViewModel
    @State private var dateFilterPresented = false

    init(service: any WeimoServicing, sessionStore: SessionStore) {
        _viewModel = StateObject(
            wrappedValue: WorkspaceViewModel(service: service, sessionStore: sessionStore)
        )
    }

    var body: some View {
        NavigationSplitView {
            sidebar
                .navigationSplitViewColumnWidth(min: 280, ideal: 320)
        } detail: {
            detail
        }
        .searchable(
            text: Binding(
                get: { viewModel.searchText },
                set: { viewModel.updateSearchText($0) }
            ),
            placement: .toolbar,
            prompt: "搜索笔记"
        )
        .toolbar { toolbarContent }
        .task {
            await viewModel.loadIfNeeded()
        }
        .sheet(item: $viewModel.editorDraft) { draft in
            MemoEditorSheet(
                draft: draft,
                isSaving: viewModel.isSaving,
                onSave: { markdown in
                    await viewModel.saveDraft(draft, markdown: markdown)
                },
                onCancel: {
                    viewModel.editorDraft = nil
                }
            )
        }
        .confirmationDialog(
            "删除笔记",
            isPresented: Binding(
                get: { viewModel.deleteCandidate != nil },
                set: { isPresented in
                    if !isPresented {
                        viewModel.deleteCandidate = nil
                    }
                }
            ),
            titleVisibility: .visible,
            presenting: viewModel.deleteCandidate
        ) { memo in
            Button("删除", role: .destructive) {
                Task { await viewModel.deleteMemo(memo) }
            }
            .accessibilityIdentifier("workspace.delete.confirm")

            Button("取消", role: .cancel) {
                viewModel.deleteCandidate = nil
            }
        } message: { _ in
            Text("确定删除这条笔记？这个操作无法撤销。")
        }
        .alert(
            "提示",
            isPresented: Binding(
                get: { viewModel.errorMessage != nil },
                set: { isPresented in
                    if !isPresented {
                        viewModel.errorMessage = nil
                    }
                }
            )
        ) {
            Button("知道了", role: .cancel) {
                viewModel.errorMessage = nil
            }
            .accessibilityIdentifier("workspace.error.dismiss")
        } message: {
            Text(viewModel.errorMessage ?? "")
        }
        .onAppear {
            viewModel.syncExpandedSidebarTags(for: viewModel.tagTree)
            viewModel.revealSelectedTagInSidebar(viewModel.selectedTag)
        }
        .onChange(of: viewModel.tagTree) { _, newValue in
            viewModel.syncExpandedSidebarTags(for: newValue)
        }
        .onChange(of: viewModel.selectedTag) { _, newValue in
            viewModel.revealSelectedTagInSidebar(newValue)
        }
    }

    @ToolbarContentBuilder
    private var toolbarContent: some ToolbarContent {
        ToolbarItemGroup {
            Button {
                dateFilterPresented.toggle()
            } label: {
                Label("日期", systemImage: "calendar")
            }
            .popover(isPresented: $dateFilterPresented, arrowEdge: .bottom) {
                DateFilterPopover(viewModel: viewModel)
                    .padding(8)
            }
            .accessibilityIdentifier("workspace.dateFilter")

            SettingsLink {
                Label("设置", systemImage: "gearshape")
            }
            .accessibilityIdentifier("workspace.settings")

            Button {
                viewModel.openNewMemo()
            } label: {
                Label("新建", systemImage: "plus")
            }
            .keyboardShortcut("n")
            .accessibilityIdentifier("workspace.newMemo")
        }
    }

    private var sidebar: some View {
        VStack(alignment: .leading, spacing: 12) {
            profilePanel

            if let stats = viewModel.stats {
                StatsPanel(
                    stats: stats,
                    activeDate: viewModel.activeHeatmapDate,
                    onSelectDate: viewModel.selectHeatmapDay
                )
            } else if viewModel.isLoading {
                ProgressView()
                    .frame(maxWidth: .infinity, alignment: .leading)
            }

            QuickActionsPanel(
                onClearTag: viewModel.clearSelectedTag,
                onToday: viewModel.selectToday
            )

            GroupBox("标签") {
                if let tagTree = viewModel.tagTree, !tagTree.children.isEmpty {
                    TagTreeOutlineView(
                        index: TagTreeIndex(root: tagTree),
                        selectedTag: viewModel.selectedTag,
                        expandedTags: $viewModel.expandedSidebarTags,
                        onSelect: viewModel.selectTag
                    )
                    .frame(minHeight: 220, maxHeight: .infinity)
                } else if viewModel.isLoading {
                    ProgressView()
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 8)
                } else {
                    Text("暂无标签")
                        .foregroundStyle(.secondary)
                        .font(.footnote)
                        .frame(maxWidth: .infinity, alignment: .leading)
                        .padding(.vertical, 8)
                }
            }
        }
        .padding(12)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }

    private var profilePanel: some View {
        GroupBox {
            HStack(spacing: 12) {
                Text(currentUserDisplayName)
                    .font(.headline)
                    .lineLimit(1)

                Spacer()

                Button(role: .destructive) {
                    viewModel.logout()
                } label: {
                    Label("登出", systemImage: "rectangle.portrait.and.arrow.right")
                }
                .accessibilityIdentifier("workspace.logout")
            }
        }
    }

    private var detail: some View {
        VStack(spacing: 0) {
            if !viewModel.activeDateFilterLabel.isEmpty || !viewModel.selectedTag.isEmpty {
                activeFiltersBar
            }

            detailContent
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }

    private var activeFiltersBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                if !viewModel.selectedTag.isEmpty {
                    FilterChip(
                        title: "#\(viewModel.selectedTag)",
                        accessibilityIdentifier: "workspace.activeFilter.tag"
                    ) {
                        viewModel.clearSelectedTag()
                    }
                }

                if !viewModel.activeDateFilterLabel.isEmpty {
                    FilterChip(
                        title: viewModel.activeDateFilterLabel,
                        accessibilityIdentifier: "workspace.activeFilter.date"
                    ) {
                        viewModel.clearDateFilter()
                    }
                }
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 10)
        }
    }

    @ViewBuilder
    private var detailContent: some View {
        if viewModel.isLoading && viewModel.memoRenderModels.isEmpty {
            VStack {
                Spacer()
                ProgressView("加载中…")
                Spacer()
            }
        } else if viewModel.memoRenderModels.isEmpty {
            ContentUnavailableView(
                emptyStateTitle,
                systemImage: "square.and.pencil",
                description: Text(emptyStateDescription)
            )
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            MemoFeedView(
                renderModels: viewModel.memoRenderModels,
                isLoadingMore: viewModel.isLoadingMore,
                onEdit: viewModel.openEditor(for:),
                onDelete: { viewModel.deleteCandidate = $0 },
                onSelectTag: viewModel.selectTag,
                onMemoAppear: { memoID in
                    Task { await viewModel.loadMoreIfNeeded(currentMemoID: memoID) }
                }
            )
        }
    }

    private var hasActiveMemoFilters: Bool {
        !viewModel.searchText.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty ||
            !viewModel.selectedTag.isEmpty ||
            !viewModel.activeDateFilterLabel.isEmpty
    }

    private var emptyStateTitle: String {
        hasActiveMemoFilters ? "没有筛选结果" : "暂无笔记"
    }

    private var emptyStateDescription: String {
        hasActiveMemoFilters ? "换个条件试试。" : "写一条，或换个上下文。"
    }

    private var currentUserDisplayName: String {
        guard let currentUser = viewModel.currentUser else {
            return "正在加载…"
        }

        return currentUser.nickname.isEmpty ? currentUser.username : currentUser.nickname
    }
}

private struct QuickActionsPanel: View {
    let onClearTag: () -> Void
    let onToday: () -> Void

    var body: some View {
        GroupBox("快捷操作") {
            VStack(alignment: .leading, spacing: 8) {
                Button(action: onClearTag) {
                    Label("全部笔记", systemImage: "tray.full")
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
                .buttonStyle(.borderless)
                .accessibilityIdentifier("workspace.quickAction.allNotes")

                Button(action: onToday) {
                    Label("今日回看", systemImage: "sun.max")
                        .frame(maxWidth: .infinity, alignment: .leading)
                }
                .buttonStyle(.borderless)
                .accessibilityIdentifier("workspace.quickAction.today")
            }
            .frame(maxWidth: .infinity, alignment: .leading)
        }
    }
}

private struct FilterChip: View {
    let title: String
    let accessibilityIdentifier: String?
    let onRemove: () -> Void

    init(
        title: String,
        accessibilityIdentifier: String? = nil,
        onRemove: @escaping () -> Void
    ) {
        self.title = title
        self.accessibilityIdentifier = accessibilityIdentifier
        self.onRemove = onRemove
    }

    var body: some View {
        HStack(spacing: 6) {
            Text(title)
                .font(.subheadline)

            Button(role: .none, action: onRemove) {
                Image(systemName: "xmark.circle.fill")
                    .foregroundStyle(.secondary)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 10)
        .padding(.vertical, 6)
        .background(
            Capsule(style: .continuous)
                .fill(Color(nsColor: .controlBackgroundColor))
        )
        .accessibilityIdentifier(accessibilityIdentifier ?? "workspace.filterChip")
    }
}

private struct MemoFeedView: View {
    @State private var didEmitFirstRow = false

    let renderModels: [MemoRenderModel]
    let isLoadingMore: Bool
    let onEdit: (Memo) -> Void
    let onDelete: (Memo) -> Void
    let onSelectTag: (String) -> Void
    let onMemoAppear: (MemoID) -> Void

    private static let performanceLog = OSLog(subsystem: "com.weimo.mac", category: .pointsOfInterest)

    var body: some View {
        List {
            ForEach(renderModels) { renderModel in
                MemoRow(
                    renderModel: renderModel,
                    onEdit: { onEdit(renderModel.memo) },
                    onDelete: { onDelete(renderModel.memo) },
                    onSelectTag: onSelectTag
                )
                .onAppear {
                    if !didEmitFirstRow {
                        didEmitFirstRow = true
                        os_signpost(.event, log: Self.performanceLog, name: "MemoFeedFirstRow")
                    }
                    onMemoAppear(renderModel.id)
                }
                .listRowInsets(EdgeInsets(top: 10, leading: 12, bottom: 10, trailing: 12))
                .accessibilityIdentifier("workspace.memoCard.\(renderModel.id)")
            }

            if isLoadingMore {
                HStack {
                    Spacer()
                    ProgressView()
                        .padding(.vertical, 6)
                        .accessibilityIdentifier("workspace.memoFeed.loadingMore")
                    Spacer()
                }
            }
        }
        .listStyle(.plain)
        .accessibilityIdentifier("workspace.memoFeed")
    }
}

private struct MemoRow: View {
    let renderModel: MemoRenderModel
    let onEdit: () -> Void
    let onDelete: () -> Void
    let onSelectTag: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            HStack {
                Text(renderModel.memo.createdAtDisplay)
                    .font(.caption)
                    .foregroundStyle(.secondary)

                Spacer()

                Menu {
                    Button("编辑", action: onEdit)
                    Button("删除", role: .destructive, action: onDelete)
                } label: {
                    Image(systemName: "ellipsis.circle")
                        .font(.title3)
                }
                .menuStyle(.borderlessButton)
                .accessibilityLabel("更多操作")
                .accessibilityIdentifier("workspace.memoCard.menu.\(renderModel.id)")
            }

            if renderModel.memo.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                Text("空白笔记")
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            } else {
                MarkdownPreviewView(
                    markdown: renderModel.memo.content,
                    style: .card,
                    maximumBlockCount: 4,
                    precomputedBlocks: renderModel.previewBlocks,
                    showsPlaceholder: false,
                    allowsTextSelection: false
                )
            }

            if !renderModel.memo.tags.isEmpty {
                FlowTags(tags: renderModel.memo.tags, onSelectTag: onSelectTag)
            }
        }
        .padding(12)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(Color(nsColor: .controlBackgroundColor))
        )
        .onTapGesture(count: 2, perform: onEdit)
    }
}

private struct FlowTags: View {
    let tags: [String]
    let onSelectTag: (String) -> Void

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 6) {
                ForEach(tags, id: \.self) { tag in
                    Button {
                        onSelectTag(tag)
                    } label: {
                        Text("#\(tag)")
                            .font(.caption)
                    }
                    .buttonStyle(.bordered)
                    .controlSize(.small)
                    .accessibilityIdentifier("workspace.memoTag.\(tag)")
                }
            }
        }
    }
}

private struct DateFilterPopover: View {
    @ObservedObject var viewModel: WorkspaceViewModel

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Picker("筛选方式", selection: Binding(
                get: { viewModel.dateMode },
                set: { viewModel.updateDateMode($0) }
            )) {
                ForEach(MemoDateFilterMode.allCases) { mode in
                    Text(mode.title).tag(mode)
                }
            }
            .pickerStyle(.segmented)

            switch viewModel.dateMode {
            case .day:
                DatePicker(
                    "日期",
                    selection: Binding(
                        get: {
                            WorkspaceDateHelpers.date(from: viewModel.dateInput) ?? Date()
                        },
                        set: { value in
                            viewModel.updateDateInput(WorkspaceDateHelpers.isoString(from: value))
                        }
                    ),
                    displayedComponents: .date
                )
            case .month:
                TextField(
                    "2026-03",
                    text: Binding(
                        get: { viewModel.dateInput },
                        set: { viewModel.updateDateInput($0) }
                    )
                )
                .accessibilityLabel("月份")
            case .year:
                TextField(
                    "2026",
                    text: Binding(
                        get: { viewModel.dateInput },
                        set: { viewModel.updateDateInput(String($0.prefix(4)).filter(\.isNumber)) }
                    )
                )
                .accessibilityLabel("年份")
            }

            HStack(spacing: 8) {
                Button("今天") {
                    viewModel.selectToday()
                }
                .accessibilityIdentifier("workspace.dateFilter.today")

                Button("本月") {
                    let now = Date()
                    let components = Calendar.current.dateComponents([.year, .month], from: now)
                    let year = components.year ?? 2026
                    let month = components.month ?? 1
                    viewModel.updateDateMode(.month)
                    viewModel.updateDateInput(String(format: "%04d-%02d", year, month))
                }

                Button("今年") {
                    let year = Calendar.current.component(.year, from: Date())
                    viewModel.updateDateMode(.year)
                    viewModel.updateDateInput(String(year))
                }
            }

            HStack {
                Spacer()
                Button("清空") {
                    viewModel.clearDateFilter()
                }
                .accessibilityIdentifier("workspace.dateFilter.clear")
            }
        }
        .padding(12)
        .frame(width: 320)
    }
}

private enum WorkspaceDateHelpers {
    static func date(from input: String) -> Date? {
        dayFormatter.date(from: input)
    }

    static func isoString(from date: Date) -> String {
        dayFormatter.string(from: date)
    }

    private static let dayFormatter: DateFormatter = {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter
    }()
}

private struct StatsPanel: View {
    let stats: Stats
    let activeDate: String
    let onSelectDate: (String) -> Void

    var body: some View {
        GroupBox("统计") {
            VStack(spacing: 12) {
                HStack(spacing: 10) {
                    StatBlock(title: "笔记", value: "\(stats.noteCount)")
                    StatBlock(title: "标签", value: "\(stats.tagCount)")
                    StatBlock(title: "天", value: "\(stats.dayCount)")
                }

                HeatmapView(stats: stats, activeDate: activeDate, onSelectDate: onSelectDate)
            }
        }
    }
}

private struct StatBlock: View {
    let title: String
    let value: String

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text(value)
                .font(.headline)
            Text(title)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(8)
        .background(
            RoundedRectangle(cornerRadius: 8, style: .continuous)
                .fill(Color(nsColor: .controlBackgroundColor))
        )
    }
}

private struct HeatmapCell: Identifiable {
    let dateString: String
    let count: Int

    var id: String { dateString }
}

private struct HeatmapView: View {
    @Environment(\.colorScheme) private var colorScheme

    let stats: Stats
    let activeDate: String
    let onSelectDate: (String) -> Void

    private let rowCount = 7
    private let cellSpacing: CGFloat = 4
    private let minimumCellSize: CGFloat = 12

    var body: some View {
        let cells = buildCells()
        let columnCount = max((cells.count + rowCount - 1) / rowCount, 1)
        let columns = Array(
            repeating: GridItem(.flexible(minimum: minimumCellSize), spacing: cellSpacing),
            count: columnCount
        )

        LazyVGrid(columns: columns, alignment: .leading, spacing: cellSpacing) {
            ForEach(transposedCells(from: cells, columnCount: columnCount)) { cell in
                Button {
                    onSelectDate(cell.dateString)
                } label: {
                    RoundedRectangle(cornerRadius: 4, style: .continuous)
                        .fill(color(for: cell.count))
                        .overlay {
                            if activeDate == cell.dateString {
                                RoundedRectangle(cornerRadius: 4, style: .continuous)
                                    .stroke(WeimoTheme.primary, lineWidth: 1.2)
                            } else if cell.count == 0 {
                                RoundedRectangle(cornerRadius: 4, style: .continuous)
                                    .stroke(
                                        WeimoTheme.border.opacity(colorScheme == .dark ? 0.38 : 0.28),
                                        lineWidth: 0.8
                                    )
                            }
                        }
                        .aspectRatio(1, contentMode: .fit)
                }
                .buttonStyle(.plain)
                .help("\(cell.dateString)：\(cell.count) 条笔记")
            }
        }
        .padding(8)
        .background(
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .fill(WeimoTheme.heatmapBackground(for: colorScheme))
        )
        .overlay {
            RoundedRectangle(cornerRadius: 10, style: .continuous)
                .strokeBorder(WeimoTheme.border.opacity(0.35), lineWidth: 1)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }

    private func buildCells(totalDays: Int = 84) -> [HeatmapCell] {
        let calendar = Calendar(identifier: .gregorian)
        let endDate = Date()
        guard let startDate = calendar.date(byAdding: .day, value: -totalDays, to: endDate) else {
            return []
        }

        let map = Dictionary(uniqueKeysWithValues: stats.dailyNoteCount.map { ($0.dateString, $0.count) })
        let start = startOfISOWeek(for: startDate)
        let end = endOfISOWeek(for: endDate)

        var cursor = start
        var cells: [HeatmapCell] = []

        while cursor <= end {
            let dayString = WorkspaceDateHelpers.isoString(from: cursor)
            cells.append(HeatmapCell(dateString: dayString, count: map[dayString] ?? 0))
            cursor = calendar.date(byAdding: .day, value: 1, to: cursor) ?? cursor
        }

        return cells
    }

    private func transposedCells(from cells: [HeatmapCell], columnCount: Int) -> [HeatmapCell] {
        guard !cells.isEmpty else { return [] }

        var reordered: [HeatmapCell] = []
        reordered.reserveCapacity(cells.count)

        for row in 0..<rowCount {
            for column in 0..<columnCount {
                let index = (column * rowCount) + row
                guard index < cells.count else { continue }
                reordered.append(cells[index])
            }
        }

        return reordered
    }

    private func startOfISOWeek(for date: Date) -> Date {
        let calendar = Calendar(identifier: .iso8601)
        let weekday = calendar.component(.weekday, from: date)
        let diff = weekday == 1 ? -6 : 2 - weekday
        return calendar.startOfDay(for: calendar.date(byAdding: .day, value: diff, to: date) ?? date)
    }

    private func endOfISOWeek(for date: Date) -> Date {
        let calendar = Calendar(identifier: .iso8601)
        let start = startOfISOWeek(for: date)
        return calendar.date(byAdding: .day, value: 6, to: start) ?? date
    }

    private func color(for count: Int) -> Color {
        WeimoTheme.heatmapColor(for: count, colorScheme: colorScheme)
    }
}
