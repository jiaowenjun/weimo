import SwiftUI
import os.signpost

enum WorkspaceJournalStyle {
    static let contentHorizontalPadding: CGFloat = 30
    static let contentVerticalPadding: CGFloat = 24
    static let cardCornerRadius: CGFloat = 30
    static let sectionCornerRadius: CGFloat = 24
    static let toolbarControlHeight: CGFloat = 40
    static let toolbarIconButtonSize: CGFloat = 40
    static let toolbarControlSpacing: CGFloat = 12
    static let toolbarSearchWidth: CGFloat = 260
    static let statsPanelSpacing: CGFloat = 18
    static let statsMetricSpacing: CGFloat = 16
    static let statsMetricValueSize: CGFloat = 40
    static let statsMetricPlaceholderHeight: CGFloat = 36
    static let statsHeatmapCornerRadius: CGFloat = 14
    static let statsLoadingHeatmapHeight: CGFloat = 132
    static let heatmapMonthLabelHeight: CGFloat = 20
    static let heatmapMonthLabelSpacing: CGFloat = 12

    static func sidebarTint(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.primary.opacity(0.08) : Color.white.opacity(0.18)
    }

    static func cardFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.panel.opacity(0.9) : Color.white.opacity(0.92)
    }

    static func softCardFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.panelSoft.opacity(0.94) : WeimoTheme.panelSoft.opacity(0.88)
    }

    static func cardBorder(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark
            ? WeimoTheme.border.opacity(0.36)
            : Color.white.opacity(0.72)
    }

    static func cardShadowColor(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? Color.black.opacity(0.24) : Color.black.opacity(0.08)
    }

    static func searchFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.panel.opacity(0.9) : Color.white.opacity(0.84)
    }

    static func searchBorder(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark
            ? WeimoTheme.border.opacity(0.32)
            : Color.white.opacity(0.74)
    }

    static func toolbarControlFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.panel.opacity(0.5) : Color.white.opacity(0.34)
    }

    static func toolbarControlBorder(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.border.opacity(0.24) : Color.white.opacity(0.5)
    }

    static func chipFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.primary.opacity(0.18) : WeimoTheme.primary.opacity(0.1)
    }

    static func selectionFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.primary.opacity(0.22) : WeimoTheme.primary.opacity(0.1)
    }

    static func selectionStroke(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.primary.opacity(0.36) : WeimoTheme.primary.opacity(0.18)
    }

    static func placeholderFill(for colorScheme: ColorScheme) -> Color {
        colorScheme == .dark ? WeimoTheme.input.opacity(0.68) : WeimoTheme.input.opacity(0.8)
    }

    static func heroGradient(for colorScheme: ColorScheme) -> LinearGradient {
        if colorScheme == .dark {
            return LinearGradient(
                colors: [
                    Color(nsColor: .systemIndigo).opacity(0.56),
                    Color(nsColor: .systemBlue).opacity(0.44),
                ],
                startPoint: .topLeading,
                endPoint: .bottomTrailing
            )
        }

        return LinearGradient(
            colors: [
                Color(nsColor: .systemIndigo).opacity(0.62),
                Color(nsColor: .systemBlue).opacity(0.48),
            ],
            startPoint: .topLeading,
            endPoint: .bottomTrailing
        )
    }
}

private struct WorkspaceStaticCardSurface: ViewModifier {
    @Environment(\.colorScheme) private var colorScheme

    let cornerRadius: CGFloat
    let fill: Color?

    func body(content: Content) -> some View {
        content
            .background {
                RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                    .fill(fill ?? WorkspaceJournalStyle.cardFill(for: colorScheme))
                    .overlay {
                        RoundedRectangle(cornerRadius: cornerRadius, style: .continuous)
                            .strokeBorder(WorkspaceJournalStyle.cardBorder(for: colorScheme), lineWidth: 1)
                    }
                    .shadow(
                        color: WorkspaceJournalStyle.cardShadowColor(for: colorScheme),
                        radius: 22,
                        x: 0,
                        y: 12
                    )
            }
    }
}

extension View {
    func workspaceStaticCardSurface(
        cornerRadius: CGFloat = WorkspaceJournalStyle.cardCornerRadius,
        fill: Color? = nil
    ) -> some View {
        modifier(WorkspaceStaticCardSurface(cornerRadius: cornerRadius, fill: fill))
    }
}

struct WorkspaceSidebarView: View {
    @Environment(\.colorScheme) private var colorScheme

    let currentUserDisplayName: String
    let stats: Stats?
    let isLoading: Bool
    let activeDate: String
    let tagTree: TagTree?
    let selectedTag: String
    @Binding var expandedTags: Set<String>
    let onSelectDate: (String) -> Void
    let onSelectTag: (String) -> Void
    let onClearTag: () -> Void
    let onToday: () -> Void
    let onLogout: () -> Void

    var body: some View {
        VStack(spacing: 16) {
            WorkspaceSidebarProfileRow(
                currentUserDisplayName: currentUserDisplayName,
                onLogout: onLogout
            )

            ScrollView(showsIndicators: false) {
                VStack(alignment: .leading, spacing: 18) {
                    WorkspaceSidebarStatsPanel(
                        stats: stats,
                        isLoading: isLoading,
                        activeDate: activeDate,
                        onSelectDate: onSelectDate
                    )
                    .accessibilityIdentifier("workspace.sidebar.statsSection")

                    WorkspaceSidebarQuickActionsPanel(
                        stats: stats,
                        activeDate: activeDate,
                        selectedTag: selectedTag,
                        onClearTag: onClearTag,
                        onToday: onToday
                    )
                    .accessibilityIdentifier("workspace.sidebar.quickActionsSection")

                    WorkspaceSidebarTagsPanel(
                        tagTree: tagTree,
                        isLoading: isLoading,
                        selectedTag: selectedTag,
                        expandedTags: $expandedTags,
                        onSelectTag: onSelectTag
                    )
                    .accessibilityIdentifier("workspace.sidebar.tagsSection")
                }
                .padding(.vertical, 4)
            }
        }
        .padding(18)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .weimoGlassSurface(.panel, tint: WorkspaceJournalStyle.sidebarTint(for: colorScheme))
        .padding(16)
    }
}

private struct WorkspaceSidebarProfileRow: View {
    @Environment(\.colorScheme) private var colorScheme

    let currentUserDisplayName: String
    let onLogout: () -> Void

    var body: some View {
        HStack(spacing: 12) {
            Text(currentUserDisplayName)
                .font(.headline)
                .lineLimit(1)
                .truncationMode(.tail)

            Spacer(minLength: 12)

            HStack(spacing: 8) {
                SettingsLink {
                    Label("设置", systemImage: "gearshape")
                        .labelStyle(.iconOnly)
                        .font(.title3)
                        .frame(width: 44, height: 44)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .foregroundStyle(WeimoTheme.primary)
                .accessibilityIdentifier("workspace.settings")
                .accessibilityLabel("设置")

                Button(role: .destructive, action: onLogout) {
                    Label("登出", systemImage: "rectangle.portrait.and.arrow.right")
                        .labelStyle(.iconOnly)
                        .font(.title3)
                        .frame(width: 44, height: 44)
                        .contentShape(Rectangle())
                }
                .buttonStyle(.plain)
                .foregroundStyle(WeimoTheme.primary)
                .accessibilityIdentifier("workspace.logout")
                .accessibilityLabel("登出")
            }
        }
        .padding(.horizontal, 18)
        .padding(.vertical, 14)
        .workspaceStaticCardSurface(
            cornerRadius: WorkspaceJournalStyle.sectionCornerRadius,
            fill: WorkspaceJournalStyle.cardFill(for: colorScheme)
        )
    }
}

private struct WorkspaceSidebarStatsPanel: View {
    @Environment(\.colorScheme) private var colorScheme

    let stats: Stats?
    let isLoading: Bool
    let activeDate: String
    let onSelectDate: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: WorkspaceJournalStyle.statsPanelSpacing) {
            if let stats {
                WorkspaceSidebarStatsMetrics(stats: stats)

                Divider()
                    .overlay(WeimoTheme.border.opacity(colorScheme == .dark ? 0.32 : 0.24))

                HeatmapView(stats: stats, activeDate: activeDate, onSelectDate: onSelectDate)
            } else if isLoading {
                WorkspaceSidebarStatsLoadingState()
            } else {
                Text("暂时还拿不到统计信息。")
                    .font(.footnote)
                    .foregroundStyle(WeimoTheme.secondaryText)
                    .frame(maxWidth: .infinity, alignment: .leading)
            }
        }
        .padding(18)
        .frame(maxWidth: .infinity, alignment: .leading)
        .workspaceStaticCardSurface(
            cornerRadius: WorkspaceJournalStyle.sectionCornerRadius,
            fill: WorkspaceJournalStyle.cardFill(for: colorScheme)
        )
    }
}

private struct WorkspaceSidebarStatsMetrics: View {
    let stats: Stats

    var body: some View {
        HStack(alignment: .top, spacing: WorkspaceJournalStyle.statsMetricSpacing) {
            WorkspaceSidebarStatsMetric(title: "笔记", value: stats.noteCount)
            WorkspaceSidebarStatsMetric(title: "标签", value: stats.tagCount)
            WorkspaceSidebarStatsMetric(title: "天", value: stats.dayCount)
        }
    }
}

private struct WorkspaceSidebarStatsMetric: View {
    let title: String
    let value: Int

    var body: some View {
        VStack(spacing: 8) {
            Text("\(value)")
                .font(.system(size: WorkspaceJournalStyle.statsMetricValueSize, weight: .bold, design: .rounded))
                .monospacedDigit()
                .lineLimit(1)
                .minimumScaleFactor(0.65)
                .foregroundStyle(WeimoTheme.foreground)
                .frame(maxWidth: .infinity, alignment: .center)

            Text(title)
                .font(.footnote)
                .foregroundStyle(WeimoTheme.secondaryText)
                .frame(maxWidth: .infinity, alignment: .center)
        }
        .frame(maxWidth: .infinity, alignment: .center)
    }
}

private struct WorkspaceSidebarStatsLoadingState: View {
    @Environment(\.colorScheme) private var colorScheme

    var body: some View {
        VStack(alignment: .leading, spacing: WorkspaceJournalStyle.statsPanelSpacing) {
            HStack(alignment: .top, spacing: WorkspaceJournalStyle.statsMetricSpacing) {
                ForEach(["笔记", "标签", "天"], id: \.self) { title in
                    VStack(spacing: 8) {
                        RoundedRectangle(cornerRadius: 10)
                            .fill(WorkspaceJournalStyle.placeholderFill(for: colorScheme))
                            .frame(maxWidth: .infinity)
                            .frame(height: WorkspaceJournalStyle.statsMetricPlaceholderHeight)

                        Text(title)
                            .font(.footnote)
                            .foregroundStyle(WeimoTheme.secondaryText)
                            .frame(maxWidth: .infinity, alignment: .center)
                    }
                    .frame(maxWidth: .infinity, alignment: .center)
                }
            }

            Divider()
                .overlay(WeimoTheme.border.opacity(colorScheme == .dark ? 0.32 : 0.24))

            ZStack {
                RoundedRectangle(cornerRadius: WorkspaceJournalStyle.statsHeatmapCornerRadius, style: .continuous)
                    .fill(WeimoTheme.heatmapBackground(for: colorScheme))
                    .overlay {
                        RoundedRectangle(cornerRadius: WorkspaceJournalStyle.statsHeatmapCornerRadius, style: .continuous)
                            .strokeBorder(WeimoTheme.border.opacity(0.35), lineWidth: 1)
                    }

                VStack(alignment: .leading, spacing: 4) {
                    ProgressView()
                        .frame(maxWidth: .infinity, alignment: .leading)

                    Text("正在加载统计信息…")
                        .font(.footnote)
                        .foregroundStyle(WeimoTheme.secondaryText)
                }
                .padding(16)
            }
            .frame(maxWidth: .infinity, minHeight: WorkspaceJournalStyle.statsLoadingHeatmapHeight)
        }
    }
}

private struct WorkspaceSidebarQuickActionsPanel: View {
    @Environment(\.colorScheme) private var colorScheme

    let stats: Stats?
    let activeDate: String
    let selectedTag: String
    let onClearTag: () -> Void
    let onToday: () -> Void

    private var isTodaySelected: Bool {
        activeDate == todayDateValue
    }

    private var todayDateValue: String {
        let components = Calendar.current.dateComponents([.year, .month, .day], from: Date())
        return String(
            format: "%04d-%02d-%02d",
            components.year ?? 0,
            components.month ?? 0,
            components.day ?? 0
        )
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            WorkspaceSidebarCollectionButton(
                title: "所有手记",
                systemImage: "square.grid.2x2",
                countText: "\(stats?.noteCount ?? 0)",
                isSelected: selectedTag.isEmpty,
                accessibilityIdentifier: "workspace.quickAction.allNotes",
                action: onClearTag
            )

            WorkspaceSidebarCollectionButton(
                title: "今日回看",
                systemImage: "sun.max.fill",
                countText: nil,
                isSelected: isTodaySelected,
                accessibilityIdentifier: "workspace.quickAction.today",
                action: onToday
            )
        }
        .padding(18)
        .workspaceStaticCardSurface(
            cornerRadius: WorkspaceJournalStyle.sectionCornerRadius,
            fill: WorkspaceJournalStyle.cardFill(for: colorScheme)
        )
    }
}

private struct WorkspaceSidebarTagsPanel: View {
    @Environment(\.colorScheme) private var colorScheme

    let tagTree: TagTree?
    let isLoading: Bool
    let selectedTag: String
    @Binding var expandedTags: Set<String>
    let onSelectTag: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 14) {
            Text("标签")
                .font(.title3.weight(.semibold))

            if let tagTree, !tagTree.children.isEmpty {
                TagTreeOutlineView(
                    index: TagTreeIndex(root: tagTree),
                    selectedTag: selectedTag,
                    expandedTags: $expandedTags,
                    onSelect: onSelectTag
                )
            } else if isLoading {
                ProgressView()
                    .padding(.vertical, 12)
            } else {
                Text("暂无标签")
                    .font(.footnote)
                    .foregroundStyle(WeimoTheme.secondaryText)
                    .padding(.vertical, 12)
            }
        }
        .padding(18)
        .workspaceStaticCardSurface(
            cornerRadius: WorkspaceJournalStyle.sectionCornerRadius,
            fill: WorkspaceJournalStyle.cardFill(for: colorScheme)
        )
    }
}

private struct WorkspaceSidebarCollectionButton: View {
    @Environment(\.colorScheme) private var colorScheme

    let title: String
    let systemImage: String
    let countText: String?
    let isSelected: Bool
    let accessibilityIdentifier: String
    let action: () -> Void

    var body: some View {
        Button(action: action) {
            HStack(spacing: 12) {
                Image(systemName: systemImage)
                    .font(.headline)
                    .foregroundStyle(isSelected ? WeimoTheme.primary : WeimoTheme.secondaryText)

                Text(title)
                    .font(.subheadline.weight(.semibold))
                    .foregroundStyle(WeimoTheme.foreground)

                Spacer()

                if let countText {
                    Text(countText)
                        .font(.headline.monospacedDigit())
                        .foregroundStyle(WeimoTheme.secondaryText)
                }
            }
            .padding(.horizontal, 14)
            .padding(.vertical, 12)
            .background(
                RoundedRectangle(cornerRadius: 18, style: .continuous)
                    .fill(
                        isSelected
                            ? WorkspaceJournalStyle.selectionFill(for: colorScheme)
                            : Color.clear
                    )
            )
            .overlay {
                if isSelected {
                    RoundedRectangle(cornerRadius: 18, style: .continuous)
                        .strokeBorder(
                            WorkspaceJournalStyle.selectionStroke(for: colorScheme),
                            lineWidth: 1
                        )
                }
            }
        }
        .buttonStyle(.plain)
        .accessibilityIdentifier(accessibilityIdentifier)
    }
}

struct WorkspaceDetailView: View {
    @ObservedObject var viewModel: WorkspaceViewModel
    @Binding var dateFilterPresented: Bool

    private var searchBinding: Binding<String> {
        Binding(
            get: { viewModel.searchText },
            set: { viewModel.updateSearchText($0) }
        )
    }

    private var hasActiveDateFilter: Bool {
        !viewModel.activeDateFilterLabel.isEmpty
    }

    var body: some View {
        VStack(spacing: 16) {
            WorkspaceFilterBar(
                selectedTag: viewModel.selectedTag,
                activeDateFilterLabel: viewModel.activeDateFilterLabel,
                helperText: viewModel.hasActiveMemoFilters ? "当前筛选" : "按时间倒序显示最近内容",
                onClearTag: viewModel.clearSelectedTag,
                onClearDate: viewModel.clearDateFilter
            )

            detailContent
        }
        .padding(.horizontal, WorkspaceJournalStyle.contentHorizontalPadding)
        .padding(.vertical, WorkspaceJournalStyle.contentVerticalPadding)
        .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .top)
        .toolbar { workspaceToolbar }
        .toolbarBackground(.thinMaterial, for: .windowToolbar)
        .toolbarBackground(.visible, for: .windowToolbar)
    }

    @ToolbarContentBuilder
    private var workspaceToolbar: some ToolbarContent {
        ToolbarItem(placement: .principal) {
            WorkspaceToolbarTitleView(title: viewModel.workspaceTitle)
        }

        ToolbarItem(placement: .primaryAction) {
            WorkspaceToolbarTrailingControls(
                searchText: searchBinding,
                hasActiveDateFilter: hasActiveDateFilter,
                dateFilterPresented: $dateFilterPresented,
                onCreateMemo: viewModel.openNewMemo
            ) {
                DateFilterPopover(viewModel: viewModel)
                    .padding(8)
            }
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
            .frame(maxWidth: .infinity, maxHeight: .infinity)
        } else if viewModel.memoRenderModels.isEmpty {
            WorkspaceEmptyStateView(
                title: viewModel.emptyStateTitle,
                description: viewModel.emptyStateDescription
            )
        } else {
            WorkspaceMemoFeedView(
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
}

private struct WorkspaceToolbarTitleView: View {
    let title: String

    var body: some View {
        Text(title)
            .font(.title3)
            .bold()
            .lineLimit(1)
            .truncationMode(.tail)
            .foregroundStyle(WeimoTheme.foreground)
            .accessibilityIdentifier("workspace.toolbar.title")
    }
}

private struct WorkspaceToolbarTrailingControls<PopoverContent: View>: View {
    @Binding var searchText: String

    let hasActiveDateFilter: Bool
    @Binding var dateFilterPresented: Bool
    let onCreateMemo: () -> Void
    private let dateFilterPopoverContent: () -> PopoverContent

    init(
        searchText: Binding<String>,
        hasActiveDateFilter: Bool,
        dateFilterPresented: Binding<Bool>,
        onCreateMemo: @escaping () -> Void,
        @ViewBuilder dateFilterPopoverContent: @escaping () -> PopoverContent
    ) {
        _searchText = searchText
        self.hasActiveDateFilter = hasActiveDateFilter
        _dateFilterPresented = dateFilterPresented
        self.onCreateMemo = onCreateMemo
        self.dateFilterPopoverContent = dateFilterPopoverContent
    }

    var body: some View {
        HStack(alignment: .center, spacing: WorkspaceJournalStyle.toolbarControlSpacing) {
            WorkspaceToolbarNewMemoButton(action: onCreateMemo)
            WorkspaceToolbarSearchField(text: $searchText)
            WorkspaceToolbarDateFilterButton(
                isActive: hasActiveDateFilter,
                isPresented: $dateFilterPresented,
                popoverContent: dateFilterPopoverContent
            )
        }
        .frame(height: WorkspaceJournalStyle.toolbarControlHeight)
    }
}

private struct WorkspaceToolbarNewMemoButton: View {
    @Environment(\.colorScheme) private var colorScheme

    let action: () -> Void

    var body: some View {
        Button("新建手记", systemImage: "plus", action: action)
            .labelStyle(.iconOnly)
            .font(.title3)
            .foregroundStyle(WeimoTheme.foreground)
            .frame(
                width: WorkspaceJournalStyle.toolbarIconButtonSize,
                height: WorkspaceJournalStyle.toolbarIconButtonSize
            )
            .background {
                Circle()
                    .fill(WorkspaceJournalStyle.toolbarControlFill(for: colorScheme))
                    .overlay {
                        Circle()
                            .strokeBorder(
                                WorkspaceJournalStyle.toolbarControlBorder(for: colorScheme),
                                lineWidth: 1
                            )
                    }
            }
            .buttonStyle(.plain)
            .accessibilityIdentifier("workspace.newMemo")
            .accessibilityLabel("新建手记")
    }
}

private struct WorkspaceToolbarSearchField: View {
    @Environment(\.colorScheme) private var colorScheme

    @Binding var text: String

    var body: some View {
        HStack(spacing: 10) {
            Image(systemName: "magnifyingglass")
                .font(.body)
                .foregroundStyle(WeimoTheme.secondaryText)
                .accessibilityHidden(true)

            TextField("搜索", text: $text)
                .textFieldStyle(.plain)
                .font(.body)
                .foregroundStyle(WeimoTheme.foreground)
                .frame(maxWidth: .infinity, maxHeight: .infinity, alignment: .leading)
                .accessibilityLabel("搜索手记")
                .accessibilityIdentifier("workspace.search")
        }
        .padding(.horizontal, 14)
        .frame(
            width: WorkspaceJournalStyle.toolbarSearchWidth,
            height: WorkspaceJournalStyle.toolbarControlHeight
        )
        .background {
            Capsule(style: .continuous)
                .fill(WorkspaceJournalStyle.toolbarControlFill(for: colorScheme))
                .overlay {
                    Capsule(style: .continuous)
                        .strokeBorder(WorkspaceJournalStyle.toolbarControlBorder(for: colorScheme), lineWidth: 1)
                }
        }
    }
}

private struct WorkspaceToolbarDateFilterButton<PopoverContent: View>: View {
    @Environment(\.colorScheme) private var colorScheme

    let isActive: Bool
    @Binding var isPresented: Bool
    private let popoverContent: () -> PopoverContent

    init(
        isActive: Bool,
        isPresented: Binding<Bool>,
        @ViewBuilder popoverContent: @escaping () -> PopoverContent
    ) {
        self.isActive = isActive
        _isPresented = isPresented
        self.popoverContent = popoverContent
    }

    var body: some View {
        Button("日期筛选", systemImage: isActive ? "calendar.badge.clock" : "calendar") {
            isPresented.toggle()
        }
        .labelStyle(.iconOnly)
        .font(.body)
        .foregroundStyle(isActive ? WeimoTheme.primary : WeimoTheme.foreground)
        .frame(
            width: WorkspaceJournalStyle.toolbarIconButtonSize,
            height: WorkspaceJournalStyle.toolbarIconButtonSize
        )
        .background {
            Circle()
                .fill(controlFillColor)
                .overlay {
                    Circle()
                        .strokeBorder(controlBorderColor, lineWidth: 1)
                }
        }
        .buttonStyle(.plain)
        .popover(isPresented: $isPresented, arrowEdge: .bottom) {
            popoverContent()
        }
        .accessibilityIdentifier("workspace.dateFilter")
        .accessibilityLabel(isActive ? "已启用日期筛选" : "按日期筛选")
    }

    private var controlFillColor: Color {
        if isActive {
            return WeimoTheme.primary.opacity(colorScheme == .dark ? 0.18 : 0.1)
        }

        return WorkspaceJournalStyle.toolbarControlFill(for: colorScheme)
    }

    private var controlBorderColor: Color {
        if isActive {
            return WeimoTheme.primary.opacity(colorScheme == .dark ? 0.42 : 0.24)
        }

        return WorkspaceJournalStyle.toolbarControlBorder(for: colorScheme)
    }
}

private struct WorkspaceFilterBar: View {
    @Environment(\.colorScheme) private var colorScheme

    let selectedTag: String
    let activeDateFilterLabel: String
    let helperText: String
    let onClearTag: () -> Void
    let onClearDate: () -> Void

    init(
        selectedTag: String,
        activeDateFilterLabel: String,
        helperText: String,
        onClearTag: @escaping () -> Void,
        onClearDate: @escaping () -> Void
    ) {
        self.selectedTag = selectedTag
        self.activeDateFilterLabel = activeDateFilterLabel
        self.helperText = helperText
        self.onClearTag = onClearTag
        self.onClearDate = onClearDate
    }

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                if !selectedTag.isEmpty {
                    WorkspaceFilterChip(
                        title: "#\(selectedTag)",
                        accessibilityIdentifier: "workspace.activeFilter.tag",
                        onRemove: onClearTag
                    )
                }

                if !activeDateFilterLabel.isEmpty {
                    WorkspaceFilterChip(
                        title: activeDateFilterLabel,
                        accessibilityIdentifier: "workspace.activeFilter.date",
                        onRemove: onClearDate
                    )
                }

                if selectedTag.isEmpty && activeDateFilterLabel.isEmpty {
                    Text(helperText)
                        .font(.footnote.weight(.medium))
                        .foregroundStyle(WeimoTheme.secondaryText)
                }
            }
            .padding(.leading, 2)
        }
        .padding(.horizontal, 14)
        .padding(.vertical, 12)
        .weimoGlassSurface(.toolbar, tint: colorScheme == .dark ? WeimoTheme.panelSoft.opacity(0.08) : Color.white.opacity(0.08))
    }
}

private struct WorkspaceFilterChip: View {
    @Environment(\.colorScheme) private var colorScheme

    let title: String
    let accessibilityIdentifier: String
    let onRemove: () -> Void

    var body: some View {
        HStack(spacing: 8) {
            Text(title)
                .font(.subheadline.weight(.medium))

            Button(action: onRemove) {
                Image(systemName: "xmark.circle.fill")
                    .font(.subheadline)
                    .foregroundStyle(WeimoTheme.secondaryText)
            }
            .buttonStyle(.plain)
        }
        .padding(.horizontal, 12)
        .padding(.vertical, 8)
        .background(WorkspaceJournalStyle.chipFill(for: colorScheme))
        .clipShape(Capsule(style: .continuous))
        .accessibilityIdentifier(accessibilityIdentifier)
    }
}

private struct WorkspaceEmptyStateView: View {
    let title: String
    let description: String

    var body: some View {
        VStack {
            Spacer()

            ContentUnavailableView(
                title,
                systemImage: "square.and.pencil",
                description: Text(description)
            )
            .padding(30)
            .frame(maxWidth: 420)
            .workspaceStaticCardSurface(cornerRadius: WorkspaceJournalStyle.sectionCornerRadius)

            Spacer()
        }
        .frame(maxWidth: .infinity, maxHeight: .infinity)
    }
}

private struct WorkspaceMemoFeedView: View {
    @State private var didEmitFirstCard = false

    let renderModels: [MemoRenderModel]
    let isLoadingMore: Bool
    let onEdit: (Memo) -> Void
    let onDelete: (Memo) -> Void
    let onSelectTag: (String) -> Void
    let onMemoAppear: (MemoID) -> Void

    private static let performanceLog = OSLog(subsystem: "com.weimo.mac", category: .pointsOfInterest)

    var body: some View {
        ScrollView(showsIndicators: false) {
            LazyVStack(spacing: 20) {
                ForEach(renderModels) { renderModel in
                    WorkspaceMemoCardView(
                        renderModel: renderModel,
                        onEdit: { onEdit(renderModel.memo) },
                        onDelete: { onDelete(renderModel.memo) },
                        onSelectTag: onSelectTag
                    )
                    .onAppear {
                        if !didEmitFirstCard {
                            didEmitFirstCard = true
                            os_signpost(.event, log: Self.performanceLog, name: "MemoFeedFirstRow")
                        }
                        onMemoAppear(renderModel.id)
                    }
                    .accessibilityIdentifier("workspace.memoCard.\(renderModel.id)")
                }

                if isLoadingMore {
                    HStack {
                        Spacer()
                        ProgressView()
                            .padding(.vertical, 10)
                            .accessibilityIdentifier("workspace.memoFeed.loadingMore")
                        Spacer()
                    }
                }
            }
            .padding(.vertical, 4)
        }
        .accessibilityIdentifier("workspace.memoFeed")
    }
}

private struct WorkspaceMemoCardView: View {
    let renderModel: MemoRenderModel
    let onEdit: () -> Void
    let onDelete: () -> Void
    let onSelectTag: (String) -> Void

    var body: some View {
        VStack(alignment: .leading, spacing: 18) {
            if !renderModel.previewBlocks.isEmpty {
                MarkdownPreviewView(
                    markdown: renderModel.memo.content,
                    style: .cardFull,
                    maximumBlockCount: nil,
                    precomputedBlocks: renderModel.previewBlocks,
                    showsPlaceholder: false,
                    allowsTextSelection: false
                )
            } else {
                Text("空白手记")
                    .font(.body)
                    .foregroundStyle(WeimoTheme.secondaryText)
            }

            if !renderModel.memo.tags.isEmpty {
                WorkspaceMemoTagChips(tags: renderModel.memo.tags, onSelectTag: onSelectTag)
            }

            Divider()
                .overlay(WeimoTheme.border.opacity(0.28))

            HStack(spacing: 12) {
                Label(renderModel.memo.createdDayDisplay, systemImage: "book.pages.fill")
                    .font(.footnote.weight(.semibold))
                    .foregroundStyle(WeimoTheme.secondaryText)

                Spacer()

                Menu {
                    Button("编辑", action: onEdit)
                    Button("删除", role: .destructive, action: onDelete)
                } label: {
                    Image(systemName: "ellipsis")
                        .font(.title3.weight(.bold))
                        .foregroundStyle(WeimoTheme.secondaryText)
                        .frame(width: 32, height: 32)
                        .contentShape(Rectangle())
                }
                .menuStyle(.borderlessButton)
                .accessibilityLabel("更多操作")
                .accessibilityIdentifier("workspace.memoCard.menu.\(renderModel.id)")
            }
        }
        .padding(24)
        .workspaceStaticCardSurface()
        .onTapGesture(count: 2, perform: onEdit)
    }
}

private struct WorkspaceMemoTagChips: View {
    @Environment(\.colorScheme) private var colorScheme

    let tags: [String]
    let onSelectTag: (String) -> Void

    var body: some View {
        ScrollView(.horizontal, showsIndicators: false) {
            HStack(spacing: 8) {
                ForEach(tags, id: \.self) { tag in
                    Button {
                        onSelectTag(tag)
                    } label: {
                        Text("#\(tag)")
                            .font(.caption.weight(.semibold))
                            .foregroundStyle(WeimoTheme.primary)
                            .padding(.horizontal, 10)
                            .padding(.vertical, 7)
                            .background(WorkspaceJournalStyle.chipFill(for: colorScheme))
                            .clipShape(Capsule(style: .continuous))
                    }
                    .buttonStyle(.plain)
                    .accessibilityIdentifier("workspace.memoTag.\(tag)")
                }
            }
        }
    }
}

struct DateFilterPopover: View {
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

private struct HeatmapCell: Identifiable {
    let dateString: String
    let count: Int

    var id: String { dateString }
}

private struct HeatmapMonthLabel: Identifiable {
    let name: String
    let columnIndex: Int

    var id: String { "\(name)-\(columnIndex)" }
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
        let monthLabels = buildMonthLabels(from: cells)
        let columns = Array(
            repeating: GridItem(.flexible(minimum: minimumCellSize), spacing: cellSpacing),
            count: columnCount
        )

        VStack(alignment: .leading, spacing: WorkspaceJournalStyle.heatmapMonthLabelSpacing) {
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
                    .accessibilityIdentifier("workspace.heatmap.day.\(cell.dateString)")
                }
            }
            .padding(8)
            .background(
                RoundedRectangle(cornerRadius: WorkspaceJournalStyle.statsHeatmapCornerRadius, style: .continuous)
                    .fill(WeimoTheme.heatmapBackground(for: colorScheme))
            )
            .overlay {
                RoundedRectangle(cornerRadius: WorkspaceJournalStyle.statsHeatmapCornerRadius, style: .continuous)
                    .strokeBorder(WeimoTheme.border.opacity(0.35), lineWidth: 1)
            }

            if !monthLabels.isEmpty {
                GeometryReader { proxy in
                    ZStack(alignment: .leading) {
                        ForEach(monthLabels) { label in
                            Text(label.name)
                                .font(.footnote)
                                .foregroundStyle(WeimoTheme.secondaryText)
                                .offset(x: monthLabelOffset(for: label.columnIndex, availableWidth: proxy.size.width, columnCount: columnCount))
                        }
                    }
                }
                .frame(height: WorkspaceJournalStyle.heatmapMonthLabelHeight)
            }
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

    private func buildMonthLabels(from cells: [HeatmapCell]) -> [HeatmapMonthLabel] {
        guard !cells.isEmpty else { return [] }

        var labels: [HeatmapMonthLabel] = []

        for index in stride(from: 0, to: cells.count, by: rowCount) {
            let column = cells[index..<min(index + rowCount, cells.count)]

            if let monthStart = column.first(where: { dayOfMonth(for: $0.dateString) == 1 }) {
                labels.append(
                    HeatmapMonthLabel(
                        name: "\(monthValue(for: monthStart.dateString))月",
                        columnIndex: index / rowCount
                    )
                )
            }
        }

        return labels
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

    private func dayOfMonth(for dateString: String) -> Int {
        guard let date = WorkspaceDateHelpers.date(from: dateString) else { return 0 }
        return Calendar(identifier: .gregorian).component(.day, from: date)
    }

    private func monthValue(for dateString: String) -> Int {
        guard let date = WorkspaceDateHelpers.date(from: dateString) else { return 0 }
        return Calendar(identifier: .gregorian).component(.month, from: date)
    }

    private func monthLabelOffset(for columnIndex: Int, availableWidth: CGFloat, columnCount: Int) -> CGFloat {
        guard columnCount > 0 else { return 0 }

        let totalSpacing = CGFloat(max(columnCount - 1, 0)) * cellSpacing
        let usableWidth = max(availableWidth - totalSpacing, CGFloat(columnCount) * minimumCellSize)
        let cellWidth = usableWidth / CGFloat(columnCount)
        return CGFloat(columnIndex) * (cellWidth + cellSpacing)
    }

    private func color(for count: Int) -> Color {
        WeimoTheme.heatmapColor(for: count, colorScheme: colorScheme)
    }
}

private struct WorkspacePreviewCanvas: View {
    let viewModel: WorkspaceViewModel

    var body: some View {
        WorkspaceRootView(viewModel: viewModel)
            .frame(width: 1360, height: 860)
    }
}

struct WorkspaceJournalViews_Previews: PreviewProvider {
    static var previews: some View {
        Group {
            WorkspacePreviewCanvas(viewModel: .preview(state: .standard))
                .previewDisplayName("Workspace Default")

            WorkspacePreviewCanvas(viewModel: .preview(state: .filtered))
                .previewDisplayName("Workspace Filtered")

            WorkspacePreviewCanvas(viewModel: .preview(state: .empty))
                .previewDisplayName("Workspace Empty")

            WorkspacePreviewCanvas(viewModel: .preview(state: .longList))
                .previewDisplayName("Workspace Long List")

            WorkspacePreviewCanvas(viewModel: .preview(state: .standard))
                .preferredColorScheme(.dark)
                .previewDisplayName("Workspace Dark")
        }
    }
}
