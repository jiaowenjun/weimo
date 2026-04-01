import Testing
@testable import weimo

@MainActor
struct MemoEditorStoreTests {
    @Test func saveUsesNormalizedInitialTagsInsteadOfPlaceholderTag() async {
        let recorder = MemoCreateRecorder()
        let store = MemoEditorStore(
            memoService: recorder,
            initialTags: [" 写作 ", " ", "方法/结构", "写作"]
        )
        store.content = "  新建一条笔记  "

        let didSave = await store.save()

        #expect(didSave)
        let lastRequest = await recorder.lastRequest
        #expect(lastRequest?.content == "新建一条笔记")
        #expect(lastRequest?.tags == ["写作", "方法/结构"])
    }

    @Test func saveWithoutSelectedTagUsesEmptyTagList() async {
        let recorder = MemoCreateRecorder()
        let store = MemoEditorStore(memoService: recorder)
        store.content = "仅内容"

        let didSave = await store.save()

        #expect(didSave)
        let lastRequest = await recorder.lastRequest
        #expect(lastRequest?.tags == [])
    }
}

private actor MemoCreateRecorder: MemoService {
    private(set) var lastRequest: MemoCreateRequestDTO?

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        _ = request
        return MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        lastRequest = request
        return 1
    }
}
