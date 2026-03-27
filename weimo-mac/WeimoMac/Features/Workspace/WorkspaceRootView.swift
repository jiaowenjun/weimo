import SwiftUI

struct WorkspaceRootView: View {
    @StateObject private var viewModel: WorkspaceViewModel
    @FocusState private var searchFocused: Bool
    @State private var dateFilterPresented = false

    init(service: any WeimoServicing, sessionStore: SessionStore) {
        _viewModel = StateObject(
            wrappedValue: WorkspaceViewModel(service: service, sessionStore: sessionStore)
        )
    }

    var body: some View {
        NavigationSplitView {
            sidebar
                .navigationSplitViewColumnWidth(min: 300, ideal: 340)
        } detail: {
            detail
                .background {
                    WeimoSceneBackground(style: .workspace)
                }
        }
        .searchable(
            text: Binding(
                get: { viewModel.searchText },
                set: { viewModel.updateSearchText($0) }
            ),
            placement: .toolbar,
            prompt: "搜索笔记"
        )
        .searchFocused($searchFocused)
        .toolbar { toolbarContent }
        .overlay(alignment: .topLeading) {
            Button(action: { searchFocused = true }) {
                Color.clear.frame(width: 1, height: 1)
            }
            .keyboardShortcut("f")
            .opacity(0.001)
            .accessibilityHidden(true)
        }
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
        .overlay {
            if let activeDialog {
                WeimoGlassOverlay {
                    dialogView(for: activeDialog)
                        .transition(.opacity.combined(with: .scale(scale: 0.98)))
                }
            }
        }
        .animation(.spring(response: 0.24, dampingFraction: 0.9), value: activeDialog?.id ?? "")
    }

    @ToolbarContentBuilder
    private var toolbarContent: some ToolbarContent {
        ToolbarItemGroup(placement: .primaryAction) {
            Button {
                dateFilterPresented.toggle()
            } label: {
                Label("日期筛选", systemImage: "calendar")
            }
            .weimoGlassButton()
            .popover(isPresented: $dateFilterPresented, arrowEdge: .bottom) {
                DateFilterPopover(viewModel: viewModel)
                    .padding(8)
            }
            .accessibilityIdentifier("workspace.dateFilter")

            SettingsLink {
                Label("设置", systemImage: "gearshape")
            }
            .weimoGlassButton()
            .accessibilityIdentifier("workspace.settings")

            Button {
                viewModel.openNewMemo()
            } label: {
                Label("新建", systemImage: "plus")
            }
            .weimoGlassButton(prominent: true)
            .keyboardShortcut("n")
            .accessibilityIdentifier("workspace.newMemo")
        }
    }

    private var sidebar: some View {
        ScrollView {
            WeimoGlassGroup(spacing: 18) {
                VStack(alignment: .leading, spacing: 18) {
                    profilePanel
                    statsAndActionsSection
                    tagsPanel
                    accountPanel
                }
                .padding(20)
            }
        }
        .background(Color.clear)
    }

    private var profilePanel: some View {
        WeimoGlassPanel(role: .panel, spacing: 10, padding: 22) {
            HStack(alignment: .top, spacing: 14) {
                VStack(alignment: .leading, spacing: 6) {
                    Text(viewModel.currentUser?.nickname ?? "正在加载…")
                        .font(.title3.weight(.semibold))

                    Text(viewModel.currentUser?.username ?? "同步账户信息中")
                        .foregroundStyle(.secondary)
                        .font(.subheadline)
                }

                Spacer()

                Image(systemName: "sparkles.rectangle.stack")
                    .font(.title3.weight(.semibold))
                    .foregroundStyle(.secondary)
            }

            Text(summaryText)
                .font(.footnote)
                .foregroundStyle(.secondary)
        }
    }

    private var statsAndActionsSection: some View {
        WeimoGlassGroup(spacing: 16) {
            VStack(spacing: 16) {
                if let stats = viewModel.stats {
                    StatsPanel(
                        stats: stats,
                        activeDate: viewModel.activeHeatmapDate,
                        onSelectDate: viewModel.selectHeatmapDay
                    )
                } else if viewModel.isLoading {
                    WeimoGlassPanel(role: .panel, padding: 18) {
                        ProgressView("加载统计中…")
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }

                QuickActionsPanel(
                    memoCount: viewModel.memos.count,
                    onClearTag: viewModel.clearSelectedTag,
                    onToday: viewModel.selectToday
                )
            }
        }
    }

    private var tagsPanel: some View {
        WeimoGlassPanel(title: "标签树", icon: "point.3.connected.trianglepath.dotted", role: .panel) {
            if let tagTree = viewModel.tagTree {
                TagTreeList(
                    nodes: tagTree.children,
                    selectedTag: viewModel.selectedTag,
                    onSelect: viewModel.selectTag
                )
            } else if viewModel.isLoading {
                ProgressView("加载标签中…")
                    .frame(maxWidth: .infinity, alignment: .leading)
            } else {
                Text("还没有可筛选的标签。")
                    .foregroundStyle(.secondary)
                    .font(.footnote)
            }
        }
    }

    private var accountPanel: some View {
        WeimoGlassPanel(title: "账户", icon: "person.crop.circle", role: .panel, spacing: 14) {
            Button(role: .destructive) {
                viewModel.logout()
            } label: {
                Label("登出", systemImage: "rectangle.portrait.and.arrow.right")
            }
            .weimoGlassButton()
        }
    }

    private var detail: some View {
        VStack(spacing: 16) {
            if !viewModel.activeDateFilterLabel.isEmpty || !viewModel.selectedTag.isEmpty {
                activeFiltersBar
            }

            detailContent
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .padding(.top, 16)
    }

    private var activeFiltersBar: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            WeimoGlassGroup(spacing: 10) {
                HStack(spacing: 10) {
                    if !viewModel.selectedTag.isEmpty {
                        FilterChip(title: "#\(viewModel.selectedTag)") {
                            viewModel.clearSelectedTag()
                        }
                    }

                    if !viewModel.activeDateFilterLabel.isEmpty {
                        FilterChip(title: viewModel.activeDateFilterLabel) {
                            viewModel.clearDateFilter()
                        }
                    }

                    Spacer(minLength: 0)
                }
            }
            .padding(.horizontal, 20)
        }
    }

    @ViewBuilder
    private var detailContent: some View {
        if viewModel.isLoading && viewModel.memos.isEmpty {
            VStack {
                Spacer()
                WeimoGlassPanel(role: .panel, padding: 20) {
                    ProgressView("正在加载工作台…")
                }
                Spacer()
            }
            .padding(.horizontal, 20)
        } else if viewModel.memos.isEmpty {
            ContentUnavailableView(
                "暂无笔记",
                systemImage: "square.and.pencil",
                description: Text("试试新建一条 Markdown 笔记，或调整搜索和日期筛选。")
            )
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            MemoFeedView(
                memos: viewModel.memos,
                hasMore: viewModel.hasMore,
                isLoadingMore: viewModel.isLoadingMore,
                onEdit: viewModel.openEditor(for:),
                onDelete: { viewModel.deleteCandidate = $0 },
                onSelectTag: viewModel.selectTag,
                onLoadMore: {
                    Task { await viewModel.loadMore() }
                }
            )
        }
    }

    private var activeDialog: WorkspaceDialogState? {
        if let memo = viewModel.deleteCandidate {
            return .delete(memo)
        }

        if let message = viewModel.errorMessage {
            return .error(message)
        }

        return nil
    }

    @ViewBuilder
    private func dialogView(for dialog: WorkspaceDialogState) -> some View {
        switch dialog {
        case let .delete(memo):
            WeimoGlassDialog(
                title: "删除笔记",
                message: "确定删除这条笔记？这个操作无法撤销。",
                systemImage: "trash",
                tint: Color.red.opacity(0.18)
            ) {
                Button("取消", role: .cancel) {
                    viewModel.deleteCandidate = nil
                }
                .weimoGlassButton()

                Button("删除", role: .destructive) {
                    Task { await viewModel.deleteMemo(memo) }
                }
                .weimoGlassButton(prominent: true)
                .accessibilityIdentifier("workspace.delete.confirm")
            }
        case let .error(message):
            WeimoGlassDialog(
                title: "提示",
                message: message,
                systemImage: "exclamationmark.circle",
                tint: Color.orange.opacity(0.18)
            ) {
                Button("知道了") {
                    viewModel.errorMessage = nil
                }
                .weimoGlassButton(prominent: true)
                .accessibilityIdentifier("workspace.error.dismiss")
            }
        }
    }

    private var summaryText: String {
        if !viewModel.searchText.isEmpty {
            return "当前正按关键词“\(viewModel.searchText)”筛选笔记。"
        }

        if !viewModel.selectedTag.isEmpty {
            return "当前标签过滤为 #\(viewModel.selectedTag)。"
        }

        if !viewModel.activeDateFilterLabel.isEmpty {
            return "当前时间范围：\(viewModel.activeDateFilterLabel)。"
        }

        return "工作区会把搜索、标签树、热力图和写作入口统一收在一处。"
    }
}

private enum WorkspaceDialogState: Identifiable {
    case delete(Memo)
    case error(String)

    var id: String {
        switch self {
        case let .delete(memo):
            return "delete-\(memo.id)"
        case let .error(message):
            return "error-\(message)"
        }
    }
}

private struct QuickActionsPanel: View {
    let memoCount: Int
    let onClearTag: () -> Void
    let onToday: () -> Void

    var body: some View {
        WeimoGlassPanel(title: "快速入口", icon: "bolt", role: .panel, spacing: 12, padding: 16) {
            WeimoGlassGroup(spacing: 12) {
                VStack(spacing: 12) {
                    Button(action: onClearTag) {
                        SidebarActionRow(
                            title: "全部笔记",
                            subtitle: "\(memoCount) 条已加载",
                            systemImage: "tray.full",
                            tint: Color.white.opacity(0.04)
                        )
                    }
                    .buttonStyle(.plain)

                    Button(action: onToday) {
                        SidebarActionRow(
                            title: "今日回看",
                            subtitle: "切换到今天的笔记",
                            systemImage: "sun.max",
                            tint: Color.accentColor.opacity(0.12)
                        )
                    }
                    .buttonStyle(.plain)
                }
            }
        }
    }
}

private struct SidebarActionRow: View {
    let title: String
    let subtitle: String
    let systemImage: String
    let tint: Color?

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: systemImage)
                .font(.title3.weight(.semibold))
                .foregroundStyle(.secondary)

            VStack(alignment: .leading, spacing: 4) {
                Text(title)
                    .font(.body.weight(.medium))

                Text(subtitle)
                    .font(.caption)
                    .foregroundStyle(.secondary)
            }

            Spacer()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(14)
        .weimoGlassSurface(.card, tint: tint, interactive: true)
    }
}

private struct FilterChip: View {
    let title: String
    let onRemove: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Text(title)
                .font(.subheadline.weight(.medium))

            Button(role: .none, action: onRemove) {
                Image(systemName: "xmark.circle.fill")
                    .foregroundStyle(.secondary)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .weimoGlassSurface(.chip, tint: Color.accentColor.opacity(0.12), interactive: true)
    }
}

private struct MemoFeedView: View {
    let memos: [Memo]
    let hasMore: Bool
    let isLoadingMore: Bool
    let onEdit: (Memo) -> Void
    let onDelete: (Memo) -> Void
    let onSelectTag: (String) -> Void
    let onLoadMore: () -> Void

    var body: some View {
        ScrollView(.vertical) {
            LazyVStack(alignment: .leading, spacing: 18) {
                ForEach(memos) { memo in
                    MemoCard(
                        memo: memo,
                        onEdit: { onEdit(memo) },
                        onDelete: { onDelete(memo) },
                        onSelectTag: onSelectTag
                    )
                }

                if hasMore {
                    LoadMoreSection(
                        isLoadingMore: isLoadingMore,
                        onLoadMore: onLoadMore
                    )
                }
            }
            .padding(.horizontal, 20)
            .padding(.bottom, 20)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }
}

private struct MemoCard: View {
    let memo: Memo
    let onEdit: () -> Void
    let onDelete: () -> Void
    let onSelectTag: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            HStack(alignment: .top) {
                VStack(alignment: .leading, spacing: 4) {
                    Text(memo.createdAtDisplay)
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text("双击卡片快速编辑")
                        .font(.caption2)
                        .foregroundStyle(.tertiary)
                }

                Spacer()

                Menu {
                    Button("编辑", action: onEdit)
                    Button("删除", role: .destructive, action: onDelete)
                } label: {
                    Image(systemName: "ellipsis")
                        .font(.headline.weight(.semibold))
                        .padding(10)
                        .weimoGlassSurface(.chip, interactive: true)
                }
                .menuStyle(.borderlessButton)
            }

            if memo.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                Text("空白笔记")
                    .foregroundStyle(.secondary)
            } else {
                MarkdownPreviewView(
                    markdown: memo.content,
                    style: .card,
                    maximumBlockCount: 4,
                    showsPlaceholder: false,
                    allowsTextSelection: false
                )
            }

            if !memo.tags.isEmpty {
                FlowTags(tags: memo.tags, onSelectTag: onSelectTag)
            }
        }
        .padding(20)
        .frame(maxWidth: .infinity, alignment: .leading)
        .weimoGlassSurface(.card, interactive: true)
        .contentShape(RoundedRectangle(cornerRadius: WeimoGlassRole.card.cornerRadius, style: .continuous))
        .onTapGesture(count: 2, perform: onEdit)
        .accessibilityIdentifier("workspace.memoCard.\(memo.id)")
    }
}

private struct LoadMoreSection: View {
    let isLoadingMore: Bool
    let onLoadMore: () -> Void

    var body: some View {
        HStack {
            Spacer()

            if isLoadingMore {
                ProgressView()
                    .padding(.vertical, 6)
            } else {
                Button("加载更多", action: onLoadMore)
                    .weimoGlassButton()
                    .accessibilityIdentifier("workspace.loadMoreMemos")
            }

            Spacer()
        }
        .frame(maxWidth: .infinity, alignment: .center)
        .padding(.top, 4)
    }
}

private struct FlowTags: View {
    let tags: [String]
    let onSelectTag: (String) -> Void

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            WeimoGlassGroup(spacing: 8) {
                HStack(spacing: 8) {
                    ForEach(tags, id: \.self) { tag in
                        Button {
                            onSelectTag(tag)
                        } label: {
                            Text("#\(tag)")
                                .font(.caption)
                        }
                        .weimoGlassButton()
                        .controlSize(.small)
                    }
                }
            }
        }
    }
}

private struct TagTreeList: View {
    let nodes: [TagTree]
    let selectedTag: String
    let onSelect: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 10) {
            ForEach(nodes) { node in
                TagTreeNodeView(node: node, selectedTag: selectedTag, onSelect: onSelect)
            }
        }
    }
}

private struct TagTreeNodeView: View {
    let node: TagTree
    let selectedTag: String
    let onSelect: (String) -> Void

    @State private var expanded = true

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
            if node.children.isEmpty {
                leafButton
            } else {
                DisclosureGroup(isExpanded: $expanded) {
                    VStack(alignment: .leading, spacing: 8) {
                        ForEach(node.children) { child in
                            TagTreeNodeView(node: child, selectedTag: selectedTag, onSelect: onSelect)
                                .padding(.leading, 12)
                        }
                    }
                    .padding(.top, 4)
                } label: {
                    HStack(spacing: 10) {
                        Text(node.label)
                            .font(.body.weight(.medium))
                        Spacer()
                        Text("\(node.itemCount)")
                            .foregroundStyle(.secondary)
                            .font(.caption)
                    }
                    .padding(.horizontal, 12)
                    .padding(.vertical, 10)
                    .weimoGlassSurface(
                        .card,
                        tint: selectedTag == node.tag ? Color.accentColor.opacity(0.12) : nil,
                        interactive: true
                    )
                }
                .tint(.primary)

                Button("筛选 #\(node.tag)") {
                    onSelect(node.tag)
                }
                .weimoGlassButton()
                .controlSize(.small)
            }
        }
    }

    private var leafButton: some View {
        Button {
            onSelect(node.tag)
        } label: {
            HStack(spacing: 10) {
                Text(node.label)
                    .font(.body.weight(.medium))
                Spacer()
                Text("\(node.itemCount)")
                    .foregroundStyle(.secondary)
                    .font(.caption)
            }
            .padding(.horizontal, 12)
            .padding(.vertical, 10)
            .weimoGlassSurface(
                .card,
                tint: selectedTag == node.tag ? Color.accentColor.opacity(0.14) : nil,
                interactive: true
            )
        }
        .buttonStyle(.plain)
    }
}

private struct DateFilterPopover: View {
    @ObservedObject var viewModel: WorkspaceViewModel

    var body: some View {
        WeimoGlassPanel(role: .overlay, spacing: 16, padding: 18) {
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
                .weimoInputFieldStyle()
            case .year:
                TextField(
                    "2026",
                    text: Binding(
                        get: { viewModel.dateInput },
                        set: { viewModel.updateDateInput(String($0.prefix(4)).filter(\.isNumber)) }
                    )
                )
                .weimoInputFieldStyle()
            }

            WeimoGlassGroup(spacing: 8) {
                HStack(spacing: 8) {
                    Button("今天") {
                        viewModel.selectToday()
                    }
                    .weimoGlassButton()
                    .accessibilityIdentifier("workspace.dateFilter.today")

                    Button("本月") {
                        let now = Date()
                        let components = Calendar.current.dateComponents([.year, .month], from: now)
                        let year = components.year ?? 2026
                        let month = components.month ?? 1
                        viewModel.updateDateMode(.month)
                        viewModel.updateDateInput(String(format: "%04d-%02d", year, month))
                    }
                    .weimoGlassButton()

                    Button("今年") {
                        let year = Calendar.current.component(.year, from: Date())
                        viewModel.updateDateMode(.year)
                        viewModel.updateDateInput(String(year))
                    }
                    .weimoGlassButton()
                }
            }

            if !viewModel.activeDateFilterLabel.isEmpty {
                Text(viewModel.activeDateFilterLabel)
                    .font(.footnote)
                    .foregroundStyle(.secondary)
            }

            HStack {
                Spacer()
                Button("清空") {
                    viewModel.clearDateFilter()
                }
                .weimoGlassButton()
                .accessibilityIdentifier("workspace.dateFilter.clear")
            }
        }
        .frame(width: 320)
    }
}

private enum WorkspaceDateHelpers {
    static func date(from input: String) -> Date? {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.date(from: input)
    }

    static func isoString(from date: Date) -> String {
        let formatter = DateFormatter()
        formatter.calendar = Calendar(identifier: .gregorian)
        formatter.locale = Locale(identifier: "en_US_POSIX")
        formatter.dateFormat = "yyyy-MM-dd"
        return formatter.string(from: date)
    }
}

private struct StatsPanel: View {
    let stats: Stats
    let activeDate: String
    let onSelectDate: (String) -> Void

    var body: some View {
        WeimoGlassPanel(title: "近期节奏", icon: "chart.bar", role: .panel, spacing: 16, padding: 18) {
            WeimoGlassGroup(spacing: 10) {
                HStack(spacing: 10) {
                    StatBlock(title: "笔记", value: "\(stats.noteCount)")
                    StatBlock(title: "标签", value: "\(stats.tagCount)")
                    StatBlock(title: "天数", value: "\(stats.dayCount)")
                }
            }

            HeatmapView(stats: stats, activeDate: activeDate, onSelectDate: onSelectDate)
        }
    }
}

private struct StatBlock: View {
    let title: String
    let value: String

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(value)
                .font(.title2.weight(.semibold))
            Text(title)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(12)
        .weimoGlassSurface(.card)
    }
}

private struct HeatmapCell: Identifiable {
    let dateString: String
    let count: Int

    var id: String { dateString }
}

private struct HeatmapView: View {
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
                                    .stroke(Color.primary, lineWidth: 1.2)
                            }
                        }
                        .aspectRatio(1, contentMode: .fit)
                }
                .buttonStyle(.plain)
                .help("\(cell.dateString)：\(cell.count) 条笔记")
            }
        }
        .padding(12)
        .background(
            RoundedRectangle(cornerRadius: 18, style: .continuous)
                .fill(Color.primary.opacity(0.05))
        )
        .overlay {
            RoundedRectangle(cornerRadius: 18, style: .continuous)
                .strokeBorder(Color.white.opacity(0.08), lineWidth: 1)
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
        switch count {
        case ..<1:
            return Color.primary.opacity(0.08)
        case 1:
            return Color.green.opacity(0.28)
        case 2...3:
            return Color.green.opacity(0.48)
        case 4...5:
            return Color.green.opacity(0.68)
        default:
            return Color.green.opacity(0.88)
        }
    }
}
