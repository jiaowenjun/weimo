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

    @Test func saveInEditModeUsesUpdateRequest() async {
        let recorder = MemoCreateRecorder()
        let store = MemoEditorStore(
            memoService: recorder,
            memoID: 42,
            initialContent: "旧内容",
            initialTags: ["写作", "写作", " 方法 "]
        )
        store.content = "  新内容  "

        let didSave = await store.save()

        #expect(didSave)
        let updateRecord = await recorder.lastUpdate
        #expect(updateRecord?.id == 42)
        #expect(updateRecord?.request == MemoUpdateRequestDTO(content: "新内容", tags: ["写作", "方法"]))
        let createCount = await recorder.createCount
        #expect(createCount == 0)
    }

    @Test func unauthorizedSaveTriggersAuthHandler() async {
        let recorder = MemoCreateRecorder(saveError: AppError.unauthorized)
        let authFailureCounter = AuthFailureCounter()
        let store = MemoEditorStore(
            memoService: recorder,
            onUnauthorized: {
                await authFailureCounter.increment()
            }
        )
        store.content = "触发未授权"

        let didSave = await store.save()

        #expect(!didSave)
        #expect(store.saveError == .unauthorized)
        let unauthorizedCount = await authFailureCounter.count
        #expect(unauthorizedCount == 1)
    }
}

private actor MemoCreateRecorder: MemoService {
    private(set) var lastRequest: MemoCreateRequestDTO?
    private(set) var lastUpdate: (id: Int, request: MemoUpdateRequestDTO)?
    private(set) var createCount = 0
    let saveError: (any Error)?

    init(saveError: (any Error)? = nil) {
        self.saveError = saveError
    }

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        _ = request
        return MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)
    }

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        if let saveError {
            throw saveError
        }
        lastRequest = request
        createCount += 1
        return 1
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        if let saveError {
            throw saveError
        }
        lastUpdate = (id, request)
        return id
    }

    func delete(id: Int) async throws -> Int {
        id
    }
}

private actor AuthFailureCounter {
    private(set) var count = 0

    func increment() {
        count += 1
    }
}
