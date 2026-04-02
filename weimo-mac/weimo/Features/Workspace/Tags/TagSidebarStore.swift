import Foundation
import Observation

@MainActor
@Observable
final class TagSidebarStore {
    private(set) var tagTree: Loadable<[TagTreeNode]> = .idle
    var selectedTag = ""
    private(set) var isRenamingTag = false
    private(set) var renameError: AppError?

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
        let normalized = Self.normalizedSelection(path)
        guard selectedTag != normalized else { return }
        selectedTag = normalized
        onSelectionChange(normalized)
    }

    func renameTag(oldTag: String, newTag: String) async -> Bool {
        guard !isRenamingTag else { return false }
        guard let normalizedOldTag = Self.normalizedTagPath(oldTag) else {
            renameError = .validationFailed(message: "缺少原标签")
            return false
        }
        guard let normalizedNewTag = Self.normalizedTagPath(newTag) else {
            renameError = .validationFailed(message: "请输入标签名称")
            return false
        }
        guard normalizedOldTag != normalizedNewTag else {
            renameError = .validationFailed(message: "标签名称未变化")
            return false
        }

        isRenamingTag = true
        renameError = nil
        defer { isRenamingTag = false }

        do {
            try await tagService.rename(oldTag: normalizedOldTag, newTag: normalizedNewTag)
            let meta = try await tagService.fetchTagMeta()
            tagTree = .loaded(TagTreeNode.sidebarRoots(from: meta))

            let remappedSelection = Self.remappedSelection(
                selectedTag,
                oldTag: normalizedOldTag,
                newTag: normalizedNewTag
            )
            if remappedSelection != selectedTag {
                selectedTag = remappedSelection
                onSelectionChange(remappedSelection)
            }

            return true
        } catch {
            let appError = AppError(from: error, fallback: "标签重命名失败")
            if appError == .unauthorized {
                await onUnauthorized()
            }
            renameError = appError
            return false
        }
    }

    func clearRenameError() {
        renameError = nil
    }

    private static func normalizedSelection(_ candidate: String) -> String {
        normalizedTagPath(candidate) ?? ""
    }

    private static func normalizedTagPath(_ candidate: String) -> String? {
        let trimmed = candidate.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmed.isEmpty ? nil : trimmed
    }

    private static func remappedSelection(_ selectedTag: String, oldTag: String, newTag: String) -> String {
        if selectedTag == oldTag {
            return newTag
        }

        let oldPrefix = "\(oldTag)/"
        guard selectedTag.hasPrefix(oldPrefix) else {
            return selectedTag
        }

        return newTag + selectedTag.dropFirst(oldTag.count)
    }
}
