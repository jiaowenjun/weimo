import Observation
import Foundation

@MainActor
@Observable
final class WorkspaceStore {
    var searchText = "" {
        didSet {
            memoListStore.updateSearch(searchText)
        }
    }
    private(set) var composingEditor: MemoEditorStore?

    let tagSidebarStore: TagSidebarStore
    let memoListStore: MemoListStore

    @ObservationIgnored private let memoService: any MemoService

    init(
        tagService: any TagService,
        memoService: any MemoService,
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void
    ) {
        self.memoService = memoService

        let memoListStore = MemoListStore(
            memoService: memoService,
            onUnauthorized: onUnauthorized
        )
        self.memoListStore = memoListStore
        self.tagSidebarStore = TagSidebarStore(
            tagService: tagService,
            onSelectionChange: { selectedTag in
                memoListStore.updateTag(selectedTag)
            },
            onUnauthorized: onUnauthorized
        )
    }

    var isComposingMemo: Bool {
        composingEditor != nil
    }

    func loadInitialData() async {
        async let tags: Void = tagSidebarStore.loadTagTree()
        async let memos: Void = memoListStore.loadFirstPage()
        await tags
        await memos
    }

    func beginComposing() {
        let initialTags = tagSidebarStore.selectedTag.isEmpty ? [] : [tagSidebarStore.selectedTag]
        composingEditor = MemoEditorStore(
            memoService: memoService,
            initialTags: initialTags
        )
    }

    func cancelComposing() {
        composingEditor = nil
    }

    func handleSaveCompleted() async {
        composingEditor = nil
        await memoListStore.loadFirstPage()
    }
}
