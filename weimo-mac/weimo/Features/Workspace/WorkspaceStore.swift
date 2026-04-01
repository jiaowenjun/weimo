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
    private(set) var memoEditor: MemoEditorStore?
    private(set) var deletingMemoID: Int?
    private(set) var deleteError: AppError?

    let tagSidebarStore: TagSidebarStore
    let memoListStore: MemoListStore

    @ObservationIgnored private let memoService: any MemoService
    @ObservationIgnored private let onUnauthorized: @MainActor @Sendable () async -> Void

    init(
        tagService: any TagService,
        memoService: any MemoService,
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void
    ) {
        self.memoService = memoService
        self.onUnauthorized = onUnauthorized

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

    var isPresentingEditor: Bool {
        memoEditor != nil
    }

    func loadInitialData() async {
        async let tags: Void = tagSidebarStore.loadTagTree()
        async let memos: Void = memoListStore.loadFirstPage()
        await tags
        await memos
    }

    func beginComposing() {
        let initialTags = tagSidebarStore.selectedTag.isEmpty ? [] : [tagSidebarStore.selectedTag]
        memoEditor = MemoEditorStore(
            memoService: memoService,
            initialTags: initialTags,
            onUnauthorized: onUnauthorized
        )
    }

    func beginEditing(_ memo: ReadingMemo) {
        memoEditor = MemoEditorStore(
            memoService: memoService,
            memoID: memo.id,
            initialContent: memo.content,
            initialTags: memo.tags,
            onUnauthorized: onUnauthorized
        )
    }

    func dismissEditor() {
        memoEditor = nil
    }

    func clearDeleteError() {
        deleteError = nil
    }

    func deleteMemo(_ memo: ReadingMemo) async {
        guard deletingMemoID != memo.id else { return }

        deletingMemoID = memo.id
        deleteError = nil
        defer { deletingMemoID = nil }

        do {
            _ = try await memoService.delete(id: memo.id)

            if memoEditor?.memoID == memo.id {
                memoEditor = nil
            }

            await memoListStore.loadFirstPage()
        } catch {
            let appError = AppError(from: error, fallback: "删除失败")
            if appError == .unauthorized {
                await onUnauthorized()
            }
            deleteError = appError
        }
    }

    func handleSaveCompleted() async {
        memoEditor = nil
        await memoListStore.loadFirstPage()
    }
}
