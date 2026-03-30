import SwiftUI

struct WorkspaceRootView: View {
    @Environment(AppSessionStore.self) private var sessionStore
    private let memoService: any MemoService
    @State private var tagSidebarStore: TagSidebarStore
    @State private var memoListStore: MemoListStore
    @State private var searchText = ""
    @State private var tapInfoMessage: String?
    @State private var composingEditor: MemoEditorStore?

    init(tagService: any TagService, memoService: any MemoService) {
        self.memoService = memoService
        _tagSidebarStore = State(initialValue: TagSidebarStore(tagService: tagService))
        _memoListStore = State(initialValue: MemoListStore(memoService: memoService))
    }

    var body: some View {
        ZStack {
            WindowBackgroundView()
                .ignoresSafeArea()

            NavigationSplitView {
                SidebarView(store: tagSidebarStore)
                    .navigationSplitViewColumnWidth(min: 200, ideal: 240)
            } detail: {
                Group {
                    if let editorStore = composingEditor {
                        MemoEditorView(
                            store: editorStore,
                            onCancel: { composingEditor = nil },
                            onSaved: {
                                composingEditor = nil
                                await memoListStore.loadFirstPage()
                            }
                        )
                    } else {
                        ReadingCardsView(store: memoListStore)
                    }
                }
            }
        }
        .toolbar {
            ToolbarItem(placement: .primaryAction) {
                Button("新建", systemImage: "plus", action: handleCreate)
                    .help("新建")
            }
        }
        .searchable(text: $searchText, placement: .toolbar, prompt: "搜索")
        .onChange(of: searchText) { _, newValue in
            memoListStore.updateSearch(newValue)
        }
        .onChange(of: tagSidebarStore.selectedTag) { _, newValue in
            memoListStore.updateTag(newValue)
        }
        .onChange(of: memoListStore.firstPageError) { _, error in
            if error == .unauthorized {
                sessionStore.handleAuthFailure()
            }
        }
        .onChange(of: tagSidebarStore.tagTreeError) { _, error in
            if error == .unauthorized {
                sessionStore.handleAuthFailure()
            }
        }
        .task {
            async let tags: Void = tagSidebarStore.loadTagTree()
            async let memos: Void = memoListStore.loadFirstPage()
            await tags
            await memos
        }
        .tapInfoAlert(message: $tapInfoMessage)
    }

    private func handleCreate() {
        composingEditor = MemoEditorStore(memoService: memoService)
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
