import SwiftUI

struct WorkspaceRootView: View {
    @StateObject private var viewModel: WorkspaceViewModel
    @State private var dateFilterPresented = false

    init(service: any WeimoServicing, sessionStore: SessionStore) {
        _viewModel = StateObject(
            wrappedValue: WorkspaceViewModel(service: service, sessionStore: sessionStore)
        )
    }

    init(viewModel: WorkspaceViewModel) {
        _viewModel = StateObject(wrappedValue: viewModel)
    }

    var body: some View {
        ZStack {
            WeimoSceneBackground(style: .workspace)

            NavigationSplitView {
                WorkspaceSidebarView(
                    currentUserDisplayName: currentUserDisplayName,
                    resultCountLabel: viewModel.resultCountLabel,
                    stats: viewModel.stats,
                    isLoading: viewModel.isLoading,
                    activeDate: viewModel.activeHeatmapDate,
                    tagTree: viewModel.tagTree,
                    selectedTag: viewModel.selectedTag,
                    expandedTags: $viewModel.expandedSidebarTags,
                    onSelectDate: viewModel.selectHeatmapDay,
                    onSelectTag: viewModel.selectTag,
                    onClearTag: viewModel.clearSelectedTag,
                    onToday: viewModel.selectToday,
                    onLogout: viewModel.logout
                )
                .navigationSplitViewColumnWidth(min: 292, ideal: 328, max: 360)
            } detail: {
                WorkspaceDetailView(
                    viewModel: viewModel,
                    dateFilterPresented: $dateFilterPresented
                )
            }
            .background(Color.clear)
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

    private var currentUserDisplayName: String {
        guard let currentUser = viewModel.currentUser else {
            return "正在加载…"
        }

        return currentUser.nickname.isEmpty ? currentUser.username : currentUser.nickname
    }
}
