import SwiftUI

struct WorkspaceRootView: View {
    @Environment(AppSessionStore.self) private var sessionStore
    private let tagService: any TagService
    private let memoService: any MemoService

    init(tagService: any TagService, memoService: any MemoService) {
        self.tagService = tagService
        self.memoService = memoService
    }

    var body: some View {
        WorkspaceRootContentView(
            tagService: tagService,
            memoService: memoService,
            sessionStore: sessionStore
        )
    }
}

private struct WorkspaceRootContentView: View {
    @State private var store: WorkspaceStore

    init(
        tagService: any TagService,
        memoService: any MemoService,
        sessionStore: AppSessionStore
    ) {
        _store = State(initialValue: WorkspaceStore(
            tagService: tagService,
            memoService: memoService,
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

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            NavigationSplitView {
                SidebarView(store: store.tagSidebarStore)
                    .navigationSplitViewColumnWidth(min: 200, ideal: 240)
            } detail: {
                if let editorStore = store.composingEditor {
                    MemoEditorView(
                        store: editorStore,
                        onCancel: store.cancelComposing,
                        onSaved: {
                            await store.handleSaveCompleted()
                        }
                    )
                } else {
                    ReadingCardsView(store: store.memoListStore)
                        .searchable(text: $store.searchText, placement: .toolbar, prompt: "搜索")
                }
            }
        }
        .toolbar {
            if !store.isComposingMemo {
                ToolbarItem(placement: .primaryAction) {
                    Button("新建", systemImage: "plus", action: store.beginComposing)
                        .help("新建")
                }
            }
        }
        .task {
            await store.loadInitialData()
        }
    }
}

#Preview {
    let composition = AppComposition.mock()
    WorkspaceRootView(
        tagService: composition.tagService,
        memoService: composition.memoService
    )
    .environment(AppSessionStore(currentUser: CurrentUser(username: "preview-user", nickname: "预览用户")))
}
