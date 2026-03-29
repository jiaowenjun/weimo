import Foundation
import Observation

@MainActor
@Observable
final class TagSidebarStore {
    private(set) var tagTree: Loadable<[TagTreeNode]> = .idle
    var selectedTag = ""

    @ObservationIgnored private let tagService: any TagService

    init(tagService: any TagService) {
        self.tagService = tagService
    }

    var tagTreeRoots: [TagTreeNode] {
        if case .loaded(let roots) = tagTree { return roots }
        return []
    }

    var isLoading: Bool {
        if case .loading = tagTree { return true }
        return false
    }

    var tagTreeError: AppError? {
        if case .failed(let error) = tagTree { return error }
        return nil
    }

    func loadTagTree() async {
        tagTree = .loading
        do {
            let meta = try await tagService.fetchTagMeta()
            tagTree = .loaded(TagTreeNode.sidebarRoots(from: meta))
        } catch {
            tagTree = .failed(AppError(from: error, fallback: "标签加载失败"))
        }
    }

    func retryLoadTagTree() async {
        await loadTagTree()
    }

    func selectTag(_ path: String) {
        let trimmed = path.trimmingCharacters(in: .whitespacesAndNewlines)
        selectedTag = trimmed.isEmpty ? "" : trimmed
    }
}
