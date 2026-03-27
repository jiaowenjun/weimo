import SwiftUI

struct WorkspaceRootView: View {
    @StateObject private var viewModel: WorkspaceViewModel
    @FocusState private var searchFocused: Bool
    @State private var dateFilterPresented = false
    @State private var expandedTags: Set<String> = []

    init(service: any WeimoServicing, sessionStore: SessionStore) {
        _viewModel = StateObject(
            wrappedValue: WorkspaceViewModel(service: service, sessionStore: sessionStore)
        )
    }

    var body: some View {
        NavigationSplitView {
            ScrollViewReader { proxy in
                sidebar
                    .navigationSplitViewColumnWidth(min: 300, ideal: 340)
                    .onAppear {
                        scrollToSelectedTag(using: proxy)
                    }
                    .onChange(of: viewModel.selectedTag) { _, _ in
                        scrollToSelectedTag(using: proxy)
                    }
                    .onChange(of: visibleTagRowIDs) { _, _ in
                        scrollToSelectedTag(using: proxy)
                    }
            }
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
        .onChange(of: viewModel.tagTree) { _, newValue in
            syncExpandedTags(for: newValue)
        }
        .onChange(of: viewModel.selectedTag) { _, newValue in
            revealSelectedTag(newValue)
        }
    }

    @ToolbarContentBuilder
    private var toolbarContent: some ToolbarContent {
        ToolbarItem(placement: .primaryAction) {
            HStack(spacing: 10) {
                HStack(spacing: 4) {
                    Button {
                        dateFilterPresented.toggle()
                    } label: {
                        WorkspaceToolbarButtonLabel(
                            title: "日期",
                            systemImage: "calendar"
                        )
                    }
                    .buttonStyle(WorkspaceToolbarSecondaryButtonStyle())
                    .popover(isPresented: $dateFilterPresented, arrowEdge: .bottom) {
                        DateFilterPopover(viewModel: viewModel)
                            .padding(8)
                    }
                    .accessibilityIdentifier("workspace.dateFilter")

                    toolbarDivider

                    SettingsLink {
                        WorkspaceToolbarButtonLabel(
                            title: "设置",
                            systemImage: "gearshape"
                        )
                    }
                    .buttonStyle(WorkspaceToolbarSecondaryButtonStyle())
                    .accessibilityIdentifier("workspace.settings")
                }
                .padding(4)
                .background(WorkspaceToolbarClusterBackground())

                Button {
                    viewModel.openNewMemo()
                } label: {
                    WorkspaceToolbarButtonLabel(
                        title: "新建",
                        systemImage: "plus",
                        prominent: true
                    )
                }
                .buttonStyle(WorkspaceToolbarProminentButtonStyle())
                .keyboardShortcut("n")
                .accessibilityIdentifier("workspace.newMemo")
            }
            .fixedSize(horizontal: true, vertical: false)
        }
    }

    private var toolbarDivider: some View {
        Rectangle()
            .fill(WeimoTheme.border.opacity(0.24))
            .frame(width: 1, height: 18)
    }

    private var sidebar: some View {
        ScrollView {
            WeimoGlassGroup(spacing: 18) {
                VStack(alignment: .leading, spacing: 18) {
                    profilePanel
                    statsAndActionsSection
                    tagsPanel
                }
                .padding(20)
            }
        }
        .background(Color.clear)
    }

    private var profilePanel: some View {
        WeimoGlassPanel(role: .panel, spacing: 10, padding: 22) {
            HStack(spacing: 14) {
                Text(currentUserDisplayName)
                    .font(.title3.weight(.semibold))
                    .lineLimit(1)

                Spacer()

                Button(role: .destructive) {
                    viewModel.logout()
                } label: {
                    Label("登出", systemImage: "rectangle.portrait.and.arrow.right")
                }
                .weimoGlassButton()
                .accessibilityIdentifier("workspace.logout")
            }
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
                        ProgressView()
                            .frame(maxWidth: .infinity, alignment: .leading)
                    }
                }

                QuickActionsPanel(
                    onClearTag: viewModel.clearSelectedTag,
                    onToday: viewModel.selectToday
                )
            }
        }
    }

    private var tagsPanel: some View {
        WeimoGlassPanel(role: .panel) {
            if let tagTree = viewModel.tagTree, !tagTree.children.isEmpty {
                TagTreeOutlineView(
                    index: TagTreeIndex(root: tagTree),
                    selectedTag: viewModel.selectedTag,
                    expandedTags: $expandedTags,
                    onSelect: viewModel.selectTag
                )
            } else if viewModel.isLoading {
                ProgressView()
                    .frame(maxWidth: .infinity, alignment: .leading)
            } else {
                Text("暂无标签")
                    .foregroundStyle(WeimoTheme.secondaryText)
                    .font(.footnote)
            }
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
                    ProgressView("加载中…")
                }
                Spacer()
            }
            .padding(.horizontal, 20)
        } else if viewModel.memos.isEmpty {
            ContentUnavailableView(
                emptyStateTitle,
                systemImage: "square.and.pencil",
                description: Text(emptyStateDescription)
            )
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else {
            MemoFeedView(
                memos: viewModel.memos,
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

    private var currentUserDisplayName: String {
        guard let currentUser = viewModel.currentUser else {
            return "正在加载…"
        }

        return currentUser.nickname.isEmpty ? currentUser.username : currentUser.nickname
    }

    private var visibleTagRowIDs: [String] {
        guard let tagTree = viewModel.tagTree else { return [] }
        let index = TagTreeIndex(root: tagTree)
        return index.visibleRows(expandedTags: expandedTags).map(\.id)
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

    private func syncExpandedTags(for tagTree: TagTree?) {
        guard let tagTree else {
            expandedTags = []
            return
        }

        let index = TagTreeIndex(root: tagTree)
        let preservedExpandedTags = Set(expandedTags.filter(index.contains))
        expandedTags = index.expandedTags(revealing: viewModel.selectedTag, from: preservedExpandedTags)
    }

    private func revealSelectedTag(_ tag: String) {
        guard let tagTree = viewModel.tagTree, !tag.isEmpty else { return }

        let index = TagTreeIndex(root: tagTree)
        expandedTags = index.expandedTags(revealing: tag, from: expandedTags)
    }

    private func scrollToSelectedTag(using proxy: ScrollViewProxy) {
        let selectedTag = viewModel.selectedTag
        guard !selectedTag.isEmpty else { return }
        guard visibleTagRowIDs.contains(selectedTag) else { return }

        DispatchQueue.main.async {
            withAnimation(.snappy(duration: 0.18, extraBounce: 0)) {
                proxy.scrollTo(selectedTag, anchor: .center)
            }
        }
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

private struct WorkspaceToolbarButtonLabel: View {
    @Environment(\.colorScheme) private var colorScheme

    let title: String
    let systemImage: String
    var prominent = false

    var body: some View {
        HStack(spacing: prominent ? 9 : 8) {
            if prominent {
                Image(systemName: systemImage)
                    .font(.system(size: 10, weight: .bold))
                    .foregroundStyle(WeimoTheme.primary)
                    .frame(width: 18, height: 18)
                    .background(
                        Circle()
                            .fill(Color.white.opacity(colorScheme == .dark ? 0.94 : 0.92))
                    )
            } else {
                Image(systemName: systemImage)
                    .font(.system(size: 12, weight: .semibold))
                    .foregroundStyle(WeimoTheme.secondaryText)
                    .frame(width: 14)
            }

            Text(title)
                .font(.system(.subheadline, design: .rounded).weight(.semibold))
                .foregroundStyle(prominent ? Color.white.opacity(0.96) : WeimoTheme.foreground)
        }
        .lineLimit(1)
    }
}

private struct WorkspaceToolbarClusterBackground: View {
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        Capsule(style: .continuous)
            .fill(colorScheme == .dark ? WeimoTheme.panel.opacity(0.74) : Color.white.opacity(0.9))
            .overlay {
                Capsule(style: .continuous)
                    .strokeBorder(
                        WeimoTheme.border.opacity(colorScheme == .dark ? 0.34 : 0.22),
                        lineWidth: 0.8
                    )
            }
            .shadow(
                color: .black.opacity(colorScheme == .dark ? 0.12 : 0.04),
                radius: 12,
                x: 0,
                y: 4
            )
    }
}

private struct WorkspaceToolbarSecondaryButtonStyle: ButtonStyle {
    @Environment(\.colorScheme) private var colorScheme

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(.horizontal, 12)
            .padding(.vertical, 8)
            .background {
                Capsule(style: .continuous)
                    .fill(
                        configuration.isPressed
                            ? WeimoTheme.primary.opacity(colorScheme == .dark ? 0.18 : 0.1)
                            : Color.clear
                    )
            }
            .contentShape(Capsule(style: .continuous))
            .scaleEffect(configuration.isPressed ? 0.985 : 1)
            .animation(.snappy(duration: 0.16, extraBounce: 0), value: configuration.isPressed)
    }
}

private struct WorkspaceToolbarProminentButtonStyle: ButtonStyle {
    @Environment(\.colorScheme) private var colorScheme

    func makeBody(configuration: Configuration) -> some View {
        configuration.label
            .padding(.horizontal, 14)
            .padding(.vertical, 9)
            .background(background(isPressed: configuration.isPressed))
            .overlay {
                Capsule(style: .continuous)
                    .strokeBorder(
                        Color.white.opacity(colorScheme == .dark ? 0.16 : 0.24),
                        lineWidth: 0.8
                    )
            }
            .contentShape(Capsule(style: .continuous))
            .shadow(
                color: WeimoTheme.primary.opacity(colorScheme == .dark ? 0.28 : 0.18),
                radius: configuration.isPressed ? 8 : 12,
                x: 0,
                y: configuration.isPressed ? 3 : 6
            )
            .scaleEffect(configuration.isPressed ? 0.985 : 1)
            .animation(.snappy(duration: 0.16, extraBounce: 0), value: configuration.isPressed)
    }

    @ViewBuilder
    private func background(isPressed: Bool) -> some View {
        Capsule(style: .continuous)
            .fill(
                LinearGradient(
                    colors: [
                        WeimoTheme.primary.opacity(colorScheme == .dark ? (isPressed ? 0.82 : 0.94) : (isPressed ? 0.88 : 1)),
                        WeimoTheme.primary.opacity(colorScheme == .dark ? (isPressed ? 0.66 : 0.78) : (isPressed ? 0.82 : 0.92)),
                    ],
                    startPoint: .topLeading,
                    endPoint: .bottomTrailing
                )
            )
    }
}

private struct QuickActionsPanel: View {
    let onClearTag: () -> Void
    let onToday: () -> Void

    var body: some View {
        WeimoGlassPanel(role: .panel, spacing: 12, padding: 16) {
            WeimoGlassGroup(spacing: 12) {
                VStack(spacing: 12) {
                    Button(action: onClearTag) {
                        SidebarActionRow(
                            title: "全部笔记",
                            systemImage: "tray.full"
                        )
                    }
                    .buttonStyle(.plain)
                    .contentShape(
                        RoundedRectangle(
                            cornerRadius: WeimoGlassRole.card.cornerRadius,
                            style: .continuous
                        )
                    )
                    .weimoGlassSurface(.card, tint: WeimoTheme.accentFill.opacity(0.5), interactive: true)
                    .accessibilityIdentifier("workspace.quickAction.allNotes")

                    Button(action: onToday) {
                        SidebarActionRow(
                            title: "今日回看",
                            systemImage: "sun.max"
                        )
                    }
                    .buttonStyle(.plain)
                    .contentShape(
                        RoundedRectangle(
                            cornerRadius: WeimoGlassRole.card.cornerRadius,
                            style: .continuous
                        )
                    )
                    .weimoGlassSurface(
                        .card,
                        tint: WeimoTheme.primary.opacity(0.12),
                        interactive: true
                    )
                    .accessibilityIdentifier("workspace.quickAction.today")
                }
            }
        }
    }
}

private struct SidebarActionRow: View {
    let title: String
    let systemImage: String

    var body: some View {
        HStack(spacing: 12) {
            Image(systemName: systemImage)
                .font(.title3.weight(.semibold))
                .foregroundStyle(WeimoTheme.secondaryText)

            Text(title)
                .font(.body.weight(.medium))

            Spacer()
        }
        .frame(maxWidth: .infinity, alignment: .leading)
        .padding(14)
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
        HStack(spacing: 8) {
            Text(title)
                .font(.subheadline.weight(.medium))

            Button(role: .none, action: onRemove) {
                Image(systemName: "xmark.circle.fill")
                    .foregroundStyle(WeimoTheme.secondaryText)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 10)
        .weimoGlassSurface(.chip, tint: WeimoTheme.primary.opacity(0.12), interactive: true)
        .accessibilityIdentifier(accessibilityIdentifier ?? "workspace.filterChip")
    }
}

private struct MemoFeedView: View {
    let memos: [Memo]
    let isLoadingMore: Bool
    let onEdit: (Memo) -> Void
    let onDelete: (Memo) -> Void
    let onSelectTag: (String) -> Void
    let onMemoAppear: (MemoID) -> Void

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
                    .onAppear {
                        onMemoAppear(memo.id)
                    }
                }

                if isLoadingMore {
                    LoadMoreProgressSection()
                }
            }
            .padding(.horizontal, 20)
            .padding(.bottom, 20)
        }
        .accessibilityIdentifier("workspace.memoFeed")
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
            HStack {
                Text(memo.createdAtDisplay)
                    .font(.caption)
                    .foregroundStyle(WeimoTheme.secondaryText)

                Spacer()

                Menu {
                    Button("编辑", action: onEdit)
                    Button("删除", role: .destructive, action: onDelete)
                } label: {
                    Image(systemName: "ellipsis")
                        .font(.title3.weight(.semibold))
                        .foregroundStyle(WeimoTheme.secondaryText)
                        .frame(width: 28, height: 28)
                }
                .menuStyle(.borderlessButton)
                .accessibilityLabel("更多操作")
                .accessibilityIdentifier("workspace.memoCard.menu.\(memo.id)")
            }

            if memo.content.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty {
                Text("空白笔记")
                    .font(.footnote)
                    .foregroundStyle(WeimoTheme.tertiaryText)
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

private struct LoadMoreProgressSection: View {
    var body: some View {
        HStack {
            Spacer()
            ProgressView()
                .padding(.vertical, 6)
                .accessibilityIdentifier("workspace.memoFeed.loadingMore")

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
                        .accessibilityIdentifier("workspace.memoTag.\(tag)")
                    }
                }
            }
        }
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
                .accessibilityLabel("月份")
            case .year:
                TextField(
                    "2026",
                    text: Binding(
                        get: { viewModel.dateInput },
                        set: { viewModel.updateDateInput(String($0.prefix(4)).filter(\.isNumber)) }
                    )
                )
                .weimoInputFieldStyle()
                .accessibilityLabel("年份")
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
        WeimoGlassPanel(role: .panel, spacing: 16, padding: 18) {
            WeimoGlassGroup(spacing: 10) {
                HStack(spacing: 10) {
                    StatBlock(title: "笔记", value: "\(stats.noteCount)")
                    StatBlock(title: "标签", value: "\(stats.tagCount)")
                    StatBlock(title: "天", value: "\(stats.dayCount)")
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
                .foregroundStyle(WeimoTheme.secondaryText)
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
        .padding(12)
        .background(
            RoundedRectangle(cornerRadius: 18, style: .continuous)
                .fill(WeimoTheme.heatmapBackground(for: colorScheme))
        )
        .overlay {
            RoundedRectangle(cornerRadius: 18, style: .continuous)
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
