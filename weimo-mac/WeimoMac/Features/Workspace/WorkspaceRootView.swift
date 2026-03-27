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
        .searchFocused($searchFocused)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button {
                    searchFocused = true
                } label: {
                    Label("搜索", systemImage: "magnifyingglass")
                }
                .keyboardShortcut("f")

                Button {
                    dateFilterPresented.toggle()
                } label: {
                    Label("日期筛选", systemImage: "calendar")
                }
                .popover(isPresented: $dateFilterPresented, arrowEdge: .bottom) {
                    DateFilterPopover(viewModel: viewModel)
                        .padding()
                }

                SettingsLink {
                    Label("设置", systemImage: "gearshape")
                }

                Button {
                    viewModel.openNewMemo()
                } label: {
                    Label("新建", systemImage: "plus")
                }
                .buttonStyle(.borderedProminent)
                .keyboardShortcut("n")
                .accessibilityIdentifier("workspace.newMemo")
            }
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
        .alert("删除笔记", isPresented: deleteAlertBinding, presenting: viewModel.deleteCandidate) { memo in
            Button("删除", role: .destructive) {
                Task { await viewModel.deleteMemo(memo) }
            }
            Button("取消", role: .cancel) {
                viewModel.deleteCandidate = nil
            }
        } message: { _ in
            Text("确定删除这条笔记？这个操作无法撤销。")
        }
        .alert("提示", isPresented: errorAlertBinding) {
            Button("知道了") {
                viewModel.errorMessage = nil
            }
        } message: {
            Text(viewModel.errorMessage ?? "")
        }
    }

    private var sidebar: some View {
        ScrollView {
            VStack(alignment: .leading, spacing: 20) {
                VStack(alignment: .leading, spacing: 6) {
                    Text(viewModel.currentUser?.nickname ?? "正在加载…")
                        .font(.title3.weight(.semibold))
                    Text(viewModel.currentUser?.username ?? "")
                        .foregroundStyle(.secondary)
                        .font(.subheadline)
                }

                if let stats = viewModel.stats {
                    StatsPanel(
                        stats: stats,
                        activeDate: viewModel.activeHeatmapDate,
                        onSelectDate: viewModel.selectHeatmapDay
                    )
                } else if viewModel.isLoading {
                    ProgressView("加载统计中…")
                }

                VStack(alignment: .leading, spacing: 10) {
                    Button {
                        viewModel.clearSelectedTag()
                    } label: {
                        SidebarActionRow(title: "全部笔记", subtitle: "\(viewModel.memos.count) 条已加载")
                    }
                    .buttonStyle(.plain)

                    Button {
                        viewModel.selectToday()
                    } label: {
                        SidebarActionRow(title: "今日回看", subtitle: "切换到今天的笔记")
                    }
                    .buttonStyle(.plain)
                }

                Divider()

                VStack(alignment: .leading, spacing: 12) {
                    Text("标签树")
                        .font(.headline)

                    if let tagTree = viewModel.tagTree {
                        TagTreeList(
                            nodes: tagTree.children,
                            selectedTag: viewModel.selectedTag,
                            onSelect: viewModel.selectTag
                        )
                    } else if viewModel.isLoading {
                        ProgressView("加载标签中…")
                    }
                }

                Divider()

                Button(role: .destructive) {
                    viewModel.logout()
                } label: {
                    Label("登出", systemImage: "rectangle.portrait.and.arrow.right")
                }
                .buttonStyle(.bordered)
            }
            .padding(20)
        }
        .background(Color(nsColor: .controlBackgroundColor))
    }

    private var detail: some View {
        VStack(spacing: 0) {
            if !viewModel.activeDateFilterLabel.isEmpty || !viewModel.selectedTag.isEmpty {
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
                    Spacer()
                }
                .padding(.horizontal, 20)
                .padding(.vertical, 12)
                .background(Color(nsColor: .windowBackgroundColor))
            }

            if viewModel.isLoading && viewModel.memos.isEmpty {
                VStack {
                    Spacer()
                    ProgressView("正在加载工作台…")
                    Spacer()
                }
            } else if viewModel.memos.isEmpty {
                ContentUnavailableView(
                    "暂无笔记",
                    systemImage: "square.and.pencil",
                    description: Text("试试新建一条 Markdown 笔记，或调整搜索和日期筛选。")
                )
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
    }

    private var deleteAlertBinding: Binding<Bool> {
        Binding(
            get: { viewModel.deleteCandidate != nil },
            set: { if !$0 { viewModel.deleteCandidate = nil } }
        )
    }

    private var errorAlertBinding: Binding<Bool> {
        Binding(
            get: { viewModel.errorMessage != nil },
            set: { if !$0 { viewModel.errorMessage = nil } }
        )
    }
}

private struct SidebarActionRow: View {
    let title: String
    let subtitle: String

    var body: some View {
        VStack(alignment: .leading, spacing: 4) {
            Text(title)
                .font(.body.weight(.medium))
            Text(subtitle)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(12)
        .background(
            RoundedRectangle(cornerRadius: 14, style: .continuous)
                .fill(Color.primary.opacity(0.04))
        )
    }
}

private struct FilterChip: View {
    let title: String
    let onRemove: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Text(title)
            Button(role: .none, action: onRemove) {
                Image(systemName: "xmark.circle.fill")
                    .foregroundStyle(.secondary)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background(
            Capsule()
                .fill(Color.primary.opacity(0.08))
        )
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
            LazyVStack(alignment: .leading, spacing: 16) {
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
            .padding(.vertical, 16)
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
    }
}

private struct MemoCard: View {
    let memo: Memo
    let onEdit: () -> Void
    let onDelete: () -> Void
    let onSelectTag: (String) -> Void

    private let cornerRadius: CGFloat = 18

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(alignment: .top) {
                Text(memo.createdAtDisplay)
                    .font(.caption)
                    .foregroundStyle(.secondary)
                Spacer()
                Menu {
                    Button("编辑", action: onEdit)
                    Button("删除", role: .destructive, action: onDelete)
                } label: {
                    Image(systemName: "ellipsis.circle")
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
        .padding(18)
        .frame(maxWidth: .infinity, alignment: .leading)
        .background(cardShape.fill(Color(nsColor: .controlBackgroundColor)))
        .overlay(
            cardShape.stroke(Color.primary.opacity(0.06), lineWidth: 1)
        )
        .shadow(color: .black.opacity(0.04), radius: 10, x: 0, y: 4)
        .contentShape(cardShape)
        .onTapGesture(count: 2, perform: onEdit)
        .accessibilityIdentifier("workspace.memoCard.\(memo.id)")
    }

    private var cardShape: RoundedRectangle {
        RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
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
        HStack {
            ForEach(tags, id: \.self) { tag in
                Button {
                    onSelectTag(tag)
                } label: {
                    Text("#\(tag)")
                        .font(.caption)
                }
                .buttonStyle(.bordered)
                .controlSize(.small)
            }
            Spacer()
        }
    }
}

private struct TagTreeList: View {
    let nodes: [TagTree]
    let selectedTag: String
    let onSelect: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 8) {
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
        VStack(alignment: .leading, spacing: 6) {
            if node.children.isEmpty {
                tagButton
            } else {
                DisclosureGroup(isExpanded: $expanded) {
                    VStack(alignment: .leading, spacing: 6) {
                        ForEach(node.children) { child in
                            TagTreeNodeView(node: child, selectedTag: selectedTag, onSelect: onSelect)
                                .padding(.leading, 12)
                        }
                    }
                    .padding(.top, 6)
                } label: {
                    HStack {
                        Text(node.label)
                        Spacer()
                        Text("\(node.itemCount)")
                            .foregroundStyle(.secondary)
                            .font(.caption)
                    }
                }
                .tint(.primary)

                Button("筛选 #\(node.tag)") {
                    onSelect(node.tag)
                }
                .font(.caption)
                .buttonStyle(.plain)
                .foregroundStyle(selectedTag == node.tag ? Color.accentColor : Color.secondary)
            }
        }
    }

    private var tagButton: some View {
        Button {
            onSelect(node.tag)
        } label: {
            HStack {
                Text(node.label)
                Spacer()
                Text("\(node.itemCount)")
                    .foregroundStyle(.secondary)
                    .font(.caption)
            }
            .padding(.horizontal, 10)
            .padding(.vertical, 8)
            .background(
                RoundedRectangle(cornerRadius: 10, style: .continuous)
                    .fill(selectedTag == node.tag ? Color.accentColor.opacity(0.18) : Color.clear)
            )
        }
        .buttonStyle(.plain)
    }
}

private struct DateFilterPopover: View {
    @ObservedObject var viewModel: WorkspaceViewModel

    var body: some View {
        VStack(alignment: .leading, spacing: 16) {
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
                .textFieldStyle(.roundedBorder)
            case .year:
                TextField(
                    "2026",
                    text: Binding(
                        get: { viewModel.dateInput },
                        set: { viewModel.updateDateInput(String($0.prefix(4)).filter(\.isNumber)) }
                    )
                )
                .textFieldStyle(.roundedBorder)
            }

            HStack {
                Button("今天") {
                    viewModel.selectToday()
                }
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
            }
        }
        .frame(width: 300)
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
        VStack(alignment: .leading, spacing: 14) {
            HStack(spacing: 12) {
                StatBlock(title: "笔记", value: "\(stats.noteCount)")
                StatBlock(title: "标签", value: "\(stats.tagCount)")
                StatBlock(title: "天数", value: "\(stats.dayCount)")
            }

            HeatmapView(stats: stats, activeDate: activeDate, onSelectDate: onSelectDate)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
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
        .background(
            RoundedRectangle(cornerRadius: 16, style: .continuous)
                .fill(Color.primary.opacity(0.04))
        )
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
                    RoundedRectangle(cornerRadius: 3, style: .continuous)
                        .fill(color(for: cell.count))
                        .overlay {
                            if activeDate == cell.dateString {
                                RoundedRectangle(cornerRadius: 3, style: .continuous)
                                    .stroke(Color.primary, lineWidth: 1)
                            }
                        }
                        .aspectRatio(1, contentMode: .fit)
                }
                .buttonStyle(.plain)
                .help("\(cell.dateString)：\(cell.count) 条笔记")
            }
        }
        .padding(2)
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
