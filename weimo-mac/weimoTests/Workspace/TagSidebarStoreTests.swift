import Foundation
import Testing
@testable import weimo

struct TagSidebarStoreTests {
    @Test @MainActor func loadTagTreeSetsLoadedState() async {
        let store = TagSidebarStore(tagService: StubTagService())

        await store.loadTagTree()

        #expect(!store.tagTreeRoots.isEmpty)
        #expect(store.isLoading == false)
        #expect(store.tagTreeError == nil)
    }

    @Test @MainActor func loadTagTreeFailureSetsFailedState() async {
        let store = TagSidebarStore(tagService: FailingTagService())

        await store.loadTagTree()

        #expect(store.tagTreeRoots.isEmpty)
        #expect(store.isLoading == false)
        #expect(store.tagTreeError != nil)
    }

    @Test @MainActor func retryLoadTagTreeReloads() async {
        let store = TagSidebarStore(tagService: StubTagService())

        await store.retryLoadTagTree()

        #expect(!store.tagTreeRoots.isEmpty)
    }

    @Test @MainActor func selectTagNormalizesAndSetsTag() {
        let store = TagSidebarStore(tagService: StubTagService())

        store.selectTag("  写作/结构  ")
        #expect(store.selectedTag == "写作/结构")

        store.selectTag("  ")
        #expect(store.selectedTag == "")

        store.selectTag("")
        #expect(store.selectedTag == "")
    }

    @Test @MainActor func renameTagRemapsSelectedPathAndReloadsTree() async {
        let service = RecordingTagService()
        let store = TagSidebarStore(tagService: service)
        store.selectTag("方法/结构")

        let renamed = await store.renameTag(oldTag: "方法", newTag: "系统")

        #expect(renamed)
        #expect(store.selectedTag == "系统/结构")
        #expect(store.renameError == nil)
        #expect(store.tagTreeRoots.map(\.path).contains("系统"))

        let lastRename = await service.lastRename
        #expect(lastRename?.oldTag == "方法")
        #expect(lastRename?.newTag == "系统")
    }

    @Test @MainActor func renameFailureSetsError() async {
        let store = TagSidebarStore(tagService: RenameFailingTagService())

        let renamed = await store.renameTag(oldTag: "方法", newTag: "系统")

        #expect(renamed == false)
        #expect(store.renameError == .networkUnavailable)
        #expect(store.isRenamingTag == false)
    }

    @Test @MainActor func unauthorizedFailureTriggersAuthHandler() async {
        let authFailureCounter = TagAuthFailureCounter()
        let store = TagSidebarStore(
            tagService: UnauthorizedTagService(),
            onUnauthorized: {
                await authFailureCounter.increment()
            }
        )

        await store.loadTagTree()

        #expect(store.tagTreeError == .unauthorized)
        let unauthorizedCount = await authFailureCounter.count
        #expect(unauthorizedCount == 1)
    }
}

private struct RenameCall: Equatable {
    let oldTag: String
    let newTag: String
}

private struct StubTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        TagTreeMetaDTO(
            label: "",
            tag: "",
            itemCount: 2,
            children: [
                TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: []),
                TagTreeMetaDTO(label: "方法", tag: "方法", itemCount: 1, children: []),
            ]
        )
    }

    func rename(oldTag: String, newTag: String) async throws {
        _ = oldTag
        _ = newTag
    }
}

private struct FailingTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        throw URLError(.cannotConnectToHost)
    }

    func rename(oldTag: String, newTag: String) async throws {
        _ = oldTag
        _ = newTag
    }
}

private actor RecordingTagService: TagService {
    private(set) var lastRename: RenameCall?
    private var renamed = false

    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        if renamed {
            return TagTreeMetaDTO(
                label: "",
                tag: "",
                itemCount: 2,
                children: [
                    TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: []),
                    TagTreeMetaDTO(
                        label: "系统",
                        tag: "系统",
                        itemCount: 1,
                        children: [
                            TagTreeMetaDTO(label: "结构", tag: "系统/结构", itemCount: 1, children: []),
                        ]
                    ),
                ]
            )
        }

        return TagTreeMetaDTO(
            label: "",
            tag: "",
            itemCount: 2,
            children: [
                TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: []),
                TagTreeMetaDTO(
                    label: "方法",
                    tag: "方法",
                    itemCount: 1,
                    children: [
                        TagTreeMetaDTO(label: "结构", tag: "方法/结构", itemCount: 1, children: []),
                    ]
                ),
            ]
        )
    }

    func rename(oldTag: String, newTag: String) async throws {
        lastRename = RenameCall(oldTag: oldTag, newTag: newTag)
        renamed = true
    }
}

private struct RenameFailingTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
    }

    func rename(oldTag: String, newTag: String) async throws {
        throw URLError(.cannotConnectToHost)
    }
}

private struct UnauthorizedTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        throw AppError.unauthorized
    }

    func rename(oldTag: String, newTag: String) async throws {
        throw AppError.unauthorized
    }
}

private actor TagAuthFailureCounter {
    private(set) var count = 0

    func increment() {
        count += 1
    }
}
