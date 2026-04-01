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
}

private struct FailingTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        throw URLError(.cannotConnectToHost)
    }
}

private struct UnauthorizedTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        throw AppError.unauthorized
    }
}

private actor TagAuthFailureCounter {
    private(set) var count = 0

    func increment() {
        count += 1
    }
}
