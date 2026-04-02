import SwiftUI

struct SidebarView: View {
    @Environment(AppSessionStore.self) private var sessionStore
    @Environment(WorkspacePreferences.self) private var preferences
    @Bindable var store: WorkspaceStore
    @State private var isShowingSettings = false

    var body: some View {
        List {
            if let currentUser = sessionStore.currentUser {
                Text(currentUser.displayName)
                    .accessibilityElement()
                    .accessibilityIdentifier("sidebarDisplayName")
                    .accessibilityLabel(currentUser.displayName)
            }

            if preferences.showsStatsPanel {
                SidebarStatsSection(store: store)
            }

            Section("快捷筛选") {
                Button(action: handleShowAllMemos) {
                    SidebarFilterRow(title: "全部笔记", isSelected: !store.hasActiveFilters)
                }
                .buttonStyle(.plain)
                .accessibilityValue(!store.hasActiveFilters ? "已选中" : "")

                Button(action: store.applyTodayFilter) {
                    SidebarFilterRow(
                        title: "今天",
                        isSelected: store.activeHeatmapDate == MemoDateFilter.todayInputValue()
                    )
                }
                .buttonStyle(.plain)

                Button(action: store.applyCurrentMonthFilter) {
                    SidebarFilterRow(title: "本月", isSelected: isCurrentMonthSelected)
                }
                .buttonStyle(.plain)

                Button(action: store.applyCurrentYearFilter) {
                    SidebarFilterRow(title: "今年", isSelected: isCurrentYearSelected)
                }
                .buttonStyle(.plain)
            }

            SidebarTagTreeView(
                store: store.tagSidebarStore,
                onRename: { oldTag, newTag in
                    await store.renameTag(oldTag: oldTag, newTag: newTag)
                }
            )
        }
        .listStyle(.sidebar)
        .toolbar {
            ToolbarItemGroup(placement: .primaryAction) {
                Button("设置", systemImage: "gearshape", action: handleShowSettings)
                    .keyboardShortcut(",", modifiers: .command)
                    .help("设置")

                Button("登出", systemImage: "rectangle.portrait.and.arrow.right", action: handleLogout)
                    .help("登出")
            }
        }
        .sheet(isPresented: $isShowingSettings) {
            WorkspaceSettingsView()
        }
    }

    private func handleShowSettings() {
        isShowingSettings = true
    }

    private func handleLogout() {
        Task {
            await sessionStore.logout()
        }
    }

    private func handleShowAllMemos() {
        store.clearAllFilters()
    }
}

#Preview {
    let composition = AppComposition.mock()
    SidebarView(store: WorkspaceStore(
        tagService: composition.tagService,
        memoService: composition.memoService,
        userService: composition.userService,
        preferences: WorkspacePreferences(
            theme: .system,
            composeWithSelectedTag: true,
            showsStatsPanel: true,
            showsDebugDetails: false,
            userDefaults: nil
        ),
        onUnauthorized: {}
    ))
    .environment(AppSessionStore(currentUser: CurrentUser(username: "preview-user", nickname: "预览用户")))
    .environment(WorkspacePreferences(
        theme: .system,
        composeWithSelectedTag: true,
        showsStatsPanel: true,
        showsDebugDetails: false,
        userDefaults: nil
    ))
}

private extension SidebarView {
    var isCurrentMonthSelected: Bool {
        guard let filter = store.activeDateFilter else {
            return false
        }

        guard filter.kind == .month else {
            return false
        }

        return filter == MemoDateFilter.parse(
            mode: .month,
            input: MemoDateFilter.currentMonthInputValue()
        )
    }

    var isCurrentYearSelected: Bool {
        guard let filter = store.activeDateFilter else {
            return false
        }

        guard filter.kind == .year else {
            return false
        }

        return filter == MemoDateFilter.parse(
            mode: .year,
            input: MemoDateFilter.currentYearInputValue()
        )
    }
}

private struct SidebarStatsSection: View {
    @Bindable var store: WorkspaceStore

    var body: some View {
        Section("概览") {
            switch store.stats {
            case .idle, .loading:
                ProgressView("加载统计中…")
                    .foregroundStyle(.secondary)
            case .failed(let error):
                Text(error.userMessage)
                    .foregroundStyle(.red)
                    .fixedSize(horizontal: false, vertical: true)

                Button("重试") {
                    Task {
                        await store.retryLoadStats()
                    }
                }
            case .loaded(let stats):
                HStack(spacing: 10) {
                    SidebarMetric(value: stats.noteCount, label: "笔记")
                    SidebarMetric(value: stats.tagCount, label: "标签")
                    SidebarMetric(value: stats.wordCount, label: "字数")
                }
                .padding(.vertical, 4)

                if !stats.recentActiveDays.isEmpty {
                    VStack(alignment: .leading, spacing: 6) {
                        Text("最近活跃")
                            .font(.caption)
                            .foregroundStyle(.secondary)

                        ForEach(stats.recentActiveDays, id: \.dayKey) { entry in
                            Button {
                                store.selectStatsDate(entry.dateString)
                            } label: {
                                HStack {
                                    Text(entry.displayLabel)
                                    Spacer()
                                    Text("\(entry.count) 条")
                                        .foregroundStyle(.secondary)
                                }
                            }
                            .buttonStyle(.plain)
                        }
                    }
                }
            }
        }
    }
}

private struct SidebarMetric: View {
    let value: Int
    let label: String

    var body: some View {
        VStack(alignment: .leading, spacing: 2) {
            Text("\(value)")
                .font(.headline)
            Text(label)
                .font(.caption)
                .foregroundStyle(.secondary)
        }
        .frame(maxWidth: .infinity, alignment: .leading)
    }
}
