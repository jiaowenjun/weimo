import SwiftUI

struct WorkspaceRootView: View {
    @Environment(AppSessionStore.self) private var sessionStore
    @Environment(WorkspacePreferences.self) private var preferences
    private let tagService: any TagService
    private let memoService: any MemoService
    private let userService: any UserService

    init(
        tagService: any TagService,
        memoService: any MemoService,
        userService: any UserService
    ) {
        self.tagService = tagService
        self.memoService = memoService
        self.userService = userService
    }

    var body: some View {
        WorkspaceRootContentView(
            tagService: tagService,
            memoService: memoService,
            userService: userService,
            sessionStore: sessionStore,
            preferences: preferences
        )
    }
}

private struct WorkspaceRootContentView: View {
    @State private var store: WorkspaceStore

    init(
        tagService: any TagService,
        memoService: any MemoService,
        userService: any UserService,
        sessionStore: AppSessionStore,
        preferences: WorkspacePreferences
    ) {
        _store = State(initialValue: WorkspaceStore(
            tagService: tagService,
            memoService: memoService,
            userService: userService,
            preferences: preferences,
            onUnauthorized: {
                await sessionStore.handleAuthFailure()
            }
        ))
    }

    var body: some View {
        WorkspaceRootLayoutView(store: store)
    }
}

private struct WorkspaceRootLayoutView: View {
    @Bindable var store: WorkspaceStore

    private var deleteErrorPresented: Binding<Bool> {
        Binding(
            get: { store.deleteError != nil },
            set: { newValue in
                if !newValue {
                    store.clearDeleteError()
                }
            }
        )
    }

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            NavigationSplitView {
                SidebarView(store: store)
                    .navigationSplitViewColumnWidth(min: 220, ideal: 280)
            } detail: {
                if let editorStore = store.memoEditor {
                    MemoEditorView(
                        store: editorStore,
                        onCancel: store.dismissEditor,
                        onSaved: {
                            await store.handleSaveCompleted()
                        }
                    )
                } else {
                    VStack(spacing: 0) {
                        WorkspaceFiltersView(store: store)

                        ReadingCardsView(
                            store: store.memoListStore,
                            deletingMemoID: store.deletingMemoID,
                            onEdit: store.beginEditing,
                            onDelete: { memo in
                                await store.deleteMemo(memo)
                            }
                        )
                        .searchable(text: $store.searchText, placement: .toolbar, prompt: "搜索")
                    }
                }
            }
        }
        .toolbar {
            if !store.isPresentingEditor {
                ToolbarItem(placement: .primaryAction) {
                    Button("新建", systemImage: "plus", action: store.beginComposing)
                        .keyboardShortcut("n", modifiers: .command)
                        .help("新建")
                }
            }
        }
        .alert("删除失败", isPresented: deleteErrorPresented) {
            Button("好", role: .cancel) {}
        } message: {
            Text(store.deleteError?.userMessage ?? "")
        }
        .task {
            await store.loadInitialData()
        }
    }
}

private struct WorkspaceFiltersView: View {
    @Environment(WorkspacePreferences.self) private var preferences
    @Bindable var store: WorkspaceStore

    private var dateModeBinding: Binding<MemoDateFilterMode> {
        Binding(
            get: { store.dateFilterMode },
            set: { store.updateDateMode($0) }
        )
    }

    private var dateValueBinding: Binding<String> {
        Binding(
            get: { store.dateFilterValue },
            set: { store.updateDateValue($0) }
        )
    }

    var body: some View {
        VStack(alignment: .leading, spacing: 12) {
            HStack(spacing: 10) {
                Text("日期")
                    .font(.callout)
                    .foregroundStyle(.secondary)

                Picker("日期模式", selection: dateModeBinding) {
                    ForEach(MemoDateFilterMode.allCases) { mode in
                        Text(mode.title).tag(mode)
                    }
                }
                .pickerStyle(.segmented)
                .frame(width: 170)

                TextField(store.dateFilterMode.placeholder, text: dateValueBinding)
                    .textFieldStyle(.roundedBorder)
                    .frame(maxWidth: 180)

                Button("今天", action: store.applyTodayFilter)
                Button("本月", action: store.applyCurrentMonthFilter)
                Button("今年", action: store.applyCurrentYearFilter)

                if store.activeDateFilter != nil {
                    Button("清除日期", action: store.clearDateFilter)
                }

                Spacer(minLength: 12)

                if store.hasActiveFilters {
                    Button("清除全部", action: store.clearAllFilters)
                }
            }

            if store.hasActiveFilters {
                ScrollView(.horizontal, showsIndicators: false) {
                    HStack(spacing: 8) {
                        if !store.tagSidebarStore.selectedTag.isEmpty {
                            FilterChip(
                                title: "标签 \(store.tagSidebarStore.selectedTag)",
                                onRemove: { store.tagSidebarStore.selectTag("") }
                            )
                        }

                        if let dateLabel = store.dateFilterLabel {
                            FilterChip(title: dateLabel, onRemove: store.clearDateFilter)
                        }

                        let trimmedSearch = store.searchText.trimmingCharacters(in: .whitespacesAndNewlines)
                        if !trimmedSearch.isEmpty {
                            FilterChip(
                                title: "搜索 \(trimmedSearch)",
                                onRemove: { store.searchText = "" }
                            )
                        }
                    }
                }
            }

            if preferences.showsDebugDetails {
                VStack(alignment: .leading, spacing: 4) {
                    Text("调试")
                        .font(.caption)
                        .foregroundStyle(.secondary)
                    Text("tag = \(store.memoListStore.query.normalizedSelectedTag ?? "nil")")
                        .font(.caption.monospaced())
                    Text("date = \(store.activeDateFilter?.label ?? "nil")")
                        .font(.caption.monospaced())
                    Text("search = \(store.memoListStore.query.normalizedSearchText ?? "nil")")
                        .font(.caption.monospaced())
                }
                .padding(10)
                .background(.regularMaterial, in: RoundedRectangle(cornerRadius: 10))
            }
        }
        .padding(.horizontal, 20)
        .padding(.vertical, 14)
        .background(.ultraThinMaterial)
        .overlay(alignment: .bottom) {
            Divider()
        }
    }
}

private struct FilterChip: View {
    let title: String
    let onRemove: () -> Void

    var body: some View {
        HStack(spacing: 6) {
            Text(title)
                .lineLimit(1)

            Button(action: onRemove) {
                Image(systemName: "xmark.circle.fill")
                    .foregroundStyle(.secondary)
            }
            .buttonStyle(.plain)
        }
        .font(.footnote)
        .padding(.horizontal, 10)
        .padding(.vertical, 6)
        .background(Color.accentColor.opacity(0.12), in: Capsule())
    }
}

#Preview {
    let composition = AppComposition.mock()
    WorkspaceRootView(
        tagService: composition.tagService,
        memoService: composition.memoService,
        userService: composition.userService
    )
    .environment(AppSessionStore(currentUser: CurrentUser(username: "preview-user", nickname: "预览用户")))
    .environment(WorkspacePreferences(
        theme: .system,
        composeWithSelectedTag: true,
        showsStatsPanel: true,
        showsDebugDetails: true,
        userDefaults: nil
    ))
}
