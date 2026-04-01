import Foundation
import Observation

@MainActor
@Observable
final class TagSidebarStore {
    private(set) var tagTree: Loadable<[TagTreeNode]> = .idle
    var selectedTag = ""

    @ObservationIgnored private let tagService: any TagService
    @ObservationIgnored private let onSelectionChange: @MainActor @Sendable (String) -> Void
    @ObservationIgnored private let onUnauthorized: @MainActor @Sendable () async -> Void

    init(
        tagService: any TagService,
        onSelectionChange: @escaping @MainActor @Sendable (String) -> Void = { _ in },
        onUnauthorized: @escaping @MainActor @Sendable () async -> Void = {}
    ) {
        self.tagService = tagService
        self.onSelectionChange = onSelectionChange
        self.onUnauthorized = onUnauthorized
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
            let appError = AppError(from: error, fallback: "标签加载失败")
            if appError == .unauthorized {
                await onUnauthorized()
            }
            tagTree = .failed(appError)
        }
    }

    func retryLoadTagTree() async {
        await loadTagTree()
    }

    func selectTag(_ path: String) {
        let trimmed = path.trimmingCharacters(in: .whitespacesAndNewlines)
        let normalized = trimmed.isEmpty ? "" : trimmed
        guard selectedTag != normalized else { return }
        selectedTag = normalized
        onSelectionChange(normalized)
    }
}
