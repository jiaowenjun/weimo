//
//  SessionStoreTests.swift
//  weimoTests
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Testing
@testable import weimo

struct SessionStoreTests {
    @Test @MainActor func loadFirstPageReadingMemosMapsMemosIntoObservableState() async {
        let suiteName = "SessionStoreTests.loadFirstPageReadingMemosMapsMemosIntoObservableState"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let firstMemoUpdatedAt = [2026, 87, 9, 30, 0, 0, 0, 0, 0]
        let secondMemoCreatedAt = [2026, 86, 8, 15, 0, 0, 0, 0, 0]
        let page = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 2,
                    ctUTC: [2026, 87, 8, 30, 0, 0, 0, 0, 0],
                    mtUTC: firstMemoUpdatedAt,
                    tags: ["写作"],
                    content: "第一条笔记"
                ),
                MemoDTO(
                    id: 1,
                    ctUTC: secondMemoCreatedAt,
                    mtUTC: [2026, 999, 8, 15, 0, 0, 0, 0, 0],
                    tags: ["随想"],
                    content: "第二条笔记"
                ),
            ],
            nextCursor: "next-page",
            hasMore: true,
            totalCount: 10
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, pageSize, tag, cursor in
                #expect(pageSize == 8)
                #expect(tag == nil)
                #expect(cursor == nil)
                return page
            }
        )
        store.accessToken = "access-token"

        await store.loadFirstPageReadingMemos()

        #expect(store.readingMemos.map(\.id) == [2, 1])
        #expect(store.readingMemos.map(\.content) == ["第一条笔记", "第二条笔记"])
        #expect(store.readingMemos.first?.updatedAt == memoUTCArrayToDate(firstMemoUpdatedAt))
        #expect(store.readingMemos.last?.updatedAt == memoUTCArrayToDate(secondMemoCreatedAt))
        #expect(store.readingMemosNextCursor == "next-page")
        #expect(store.readingMemosError == nil)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingReadingMemos == false)
        #expect(store.isLoadingMoreReadingMemos == false)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func clearLoginErrorRemovesCurrentError() async {
        let suiteName = "SessionStoreTests.clearLoginErrorRemovesCurrentError"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage
        )

        await store.login(username: "", password: "")

        #expect(store.loginError == "请填写用户名")

        store.clearLoginError()

        #expect(store.loginError == nil)
        #expect(store.accessToken == nil)
        #expect(store.currentUser == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func restoreFailureClearsPersistedToken() async {
        let suiteName = "SessionStoreTests.restoreFailureClearsPersistedToken"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        tokenStorage.save(token: "persisted-token")

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            loginRequest: { _ in
                TokenResponse(token: "unused", tokenType: "bearer")
            },
            fetchCurrentUser: { _ in
                throw AuthHTTPError(statusCode: 401, data: Data())
            },
            fetchTagMeta: { _ in
                Issue.record("Restore should not fetch tag metadata after user lookup fails.")
                return TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
            }
        )

        await store.restoreSessionIfNeeded()

        #expect(store.didAttemptRestore)
        #expect(store.accessToken == nil)
        #expect(store.currentUser == nil)
        #expect(tokenStorage.loadToken() == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func mockAuthSkipsRestoreAndLeavesPersistedTokenUntouched() async {
        let suiteName = "SessionStoreTests.mockAuthSkipsRestoreAndLeavesPersistedTokenUntouched"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        tokenStorage.save(token: "persisted-token")

        let mockUser = CurrentUser(username: "weimo-ui-test", nickname: "测试用户")
        let store = SessionStore(
            configuration: AppConfiguration(
                apiBaseURL: AppConfiguration.defaultAPIBaseURL,
                usesMockAuthentication: true,
                mockUser: mockUser
            ),
            tokenStorage: tokenStorage,
            loginRequest: { _ in
                Issue.record("Mock auth should not call login.")
                return TokenResponse(token: "unexpected", tokenType: "bearer")
            },
            fetchCurrentUser: { _ in
                Issue.record("Mock auth should not fetch the current user.")
                return mockUser
            },
            fetchTagMeta: { _ in
                Issue.record("Mock auth should not fetch tag metadata.")
                return TagTreeMetaDTO(label: "", tag: "", itemCount: 0, children: [])
            },
            fetchMemoSearchPage: { _, _, _, _ in
                Issue.record("Mock auth should not fetch memos.")
                return MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)
            }
        )

        await store.restoreSessionIfNeeded()

        #expect(store.didAttemptRestore)
        #expect(store.accessToken == AppConfiguration.mockAccessToken)
        #expect(store.currentUser == mockUser)
        #expect(store.tagTreeRoots == TagTreeNode.sampleTree)
        #expect(store.readingMemos == ReadingMemo.samples)
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.readingMemosError == nil)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingMoreReadingMemos == false)
        #expect(tokenStorage.loadToken() == "persisted-token")

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func logoutClearsLoadedTagTreeState() async {
        let suiteName = "SessionStoreTests.logoutClearsLoadedTagTreeState"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let currentUser = CurrentUser(username: "tester", nickname: "测试用户")
        let memoPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 3,
                    ctUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 88, 11, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "已加载笔记"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )
        let tagMeta = TagTreeMetaDTO(
            label: "",
            tag: "",
            itemCount: 1,
            children: [
                TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: [])
            ]
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            loginRequest: { _ in
                TokenResponse(token: "persisted-token", tokenType: "bearer")
            },
            fetchCurrentUser: { _ in
                currentUser
            },
            fetchTagMeta: { _ in
                tagMeta
            },
            fetchMemoSearchPage: { _, _, _, _ in
                memoPage
            }
        )

        await store.login(username: "tester", password: "secret")
        store.selectedTag = "写作"
        store.readingMemosLoadMoreError = "网络不可用，请检查连接"
        store.isLoadingMoreReadingMemos = true
        store.logout()

        #expect(store.accessToken == nil)
        #expect(store.currentUser == nil)
        #expect(store.selectedTag.isEmpty)
        #expect(store.tagTreeRoots.isEmpty)
        #expect(store.readingMemos.isEmpty)
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.tagTreeError == nil)
        #expect(store.readingMemosError == nil)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingTagTree == false)
        #expect(store.isLoadingReadingMemos == false)
        #expect(store.isLoadingMoreReadingMemos == false)
        #expect(tokenStorage.loadToken() == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func staleReadingMemoResponseDoesNotOverwriteLoggedOutState() async {
        let suiteName = "SessionStoreTests.staleReadingMemoResponseDoesNotOverwriteLoggedOutState"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let memoGate = MemoSearchGate()
        let delayedPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 9,
                    ctUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0],
                    tags: [],
                    content: "过期返回"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, _, _, _ in
                await memoGate.wait()
            }
        )
        store.accessToken = "stale-token"

        let loadTask = Task {
            await store.loadFirstPageReadingMemos()
        }

        for _ in 0..<20 {
            if await memoGate.isSuspended {
                break
            }

            await Task.yield()
        }

        store.logout()
        await memoGate.resume(with: delayedPage)
        await loadTask.value

        #expect(store.accessToken == nil)
        #expect(store.readingMemos.isEmpty)
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.readingMemosError == nil)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingReadingMemos == false)
        #expect(store.isLoadingMoreReadingMemos == false)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func loadFirstPageReadingMemosUsesNormalizedSelectedTagFilter() async {
        let suiteName = "SessionStoreTests.loadFirstPageReadingMemosUsesNormalizedSelectedTagFilter"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let page = MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, pageSize, tag, cursor in
                #expect(pageSize == 8)
                #expect(tag == "写作/结构")
                #expect(cursor == nil)
                return page
            }
        )
        store.accessToken = "access-token"
        store.selectedTag = " \n写作/结构  "

        await store.loadFirstPageReadingMemos()

        #expect(store.readingMemos.isEmpty)
        #expect(store.readingMemosError == nil)
        #expect(store.isLoadingReadingMemos == false)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func newerTagSelectionResponseWinsOverOlderResponse() async {
        let suiteName = "SessionStoreTests.newerTagSelectionResponseWinsOverOlderResponse"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let memoGate = TaggedMemoSearchGate()
        let olderPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 1,
                    ctUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 88, 10, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "较早标签"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )
        let newerPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 2,
                    ctUTC: [2026, 89, 11, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 89, 11, 0, 0, 0, 0, 0, 0],
                    tags: ["方法"],
                    content: "当前标签"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, _, tag, cursor in
                #expect(cursor == nil)
                return await memoGate.wait(for: tag)
            }
        )
        store.accessToken = "access-token"
        store.selectedTag = "写作"

        let olderLoadTask = Task {
            await store.loadFirstPageReadingMemos()
        }

        for _ in 0..<20 {
            if await memoGate.isSuspended(for: "写作") {
                break
            }

            await Task.yield()
        }

        store.selectedTag = "方法"
        let newerLoadTask = Task {
            await store.loadFirstPageReadingMemos()
        }

        for _ in 0..<20 {
            if await memoGate.isSuspended(for: "方法") {
                break
            }

            await Task.yield()
        }

        await memoGate.resume(for: "方法", with: newerPage)
        await newerLoadTask.value

        #expect(store.readingMemos.map(\.content) == ["当前标签"])
        #expect(store.isLoadingReadingMemos == false)
        #expect(store.readingMemosError == nil)

        await memoGate.resume(for: "写作", with: olderPage)
        await olderLoadTask.value

        #expect(store.selectedTag == "方法")
        #expect(store.readingMemos.map(\.content) == ["当前标签"])
        #expect(store.isLoadingReadingMemos == false)
        #expect(store.readingMemosError == nil)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func loadMoreReadingMemosAppendsNextPageUsingCurrentCursor() async {
        let suiteName = "SessionStoreTests.loadMoreReadingMemosAppendsNextPageUsingCurrentCursor"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let recorder = MemoSearchRequestRecorder()
        let firstPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 2,
                    ctUTC: [2026, 90, 9, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 90, 9, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "第一页"
                )
            ],
            nextCursor: "cursor-2",
            hasMore: true,
            totalCount: 2
        )
        let secondPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 1,
                    ctUTC: [2026, 90, 8, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 90, 8, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "第二页"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 2
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, pageSize, tag, cursor in
                await recorder.record(
                    MemoSearchRequestRecord(pageSize: pageSize, tag: tag, cursor: cursor)
                )

                if cursor == nil {
                    return firstPage
                }

                if cursor == "cursor-2" {
                    return secondPage
                }

                Issue.record("Unexpected cursor: \(cursor ?? "nil")")
                return MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)
            }
        )
        store.accessToken = "access-token"

        await store.loadFirstPageReadingMemos()
        await store.loadMoreReadingMemos()

        #expect(store.readingMemos.map(\.content) == ["第一页", "第二页"])
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.hasMoreReadingMemos == false)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingMoreReadingMemos == false)
        #expect(
            await recorder.records == [
                MemoSearchRequestRecord(pageSize: 8, tag: nil, cursor: nil),
                MemoSearchRequestRecord(pageSize: 8, tag: nil, cursor: "cursor-2"),
            ]
        )

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func loadMoreReadingMemosDoesNothingWhenNextCursorIsNil() async {
        let suiteName = "SessionStoreTests.loadMoreReadingMemosDoesNothingWhenNextCursorIsNil"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let recorder = MemoSearchRequestRecorder()
        let firstPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 7,
                    ctUTC: [2026, 90, 7, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 90, 7, 0, 0, 0, 0, 0, 0],
                    tags: ["方法"],
                    content: "只有一页"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, pageSize, tag, cursor in
                await recorder.record(
                    MemoSearchRequestRecord(pageSize: pageSize, tag: tag, cursor: cursor)
                )
                return firstPage
            }
        )
        store.accessToken = "access-token"

        await store.loadFirstPageReadingMemos()
        await store.loadMoreReadingMemos()

        #expect(store.readingMemos.map(\.content) == ["只有一页"])
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.hasMoreReadingMemos == false)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(await recorder.records.count == 1)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func retryLoadMoreReadingMemosAppendsAfterFailure() async {
        let suiteName = "SessionStoreTests.retryLoadMoreReadingMemosAppendsAfterFailure"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let recorder = MemoSearchRequestRecorder()
        let loadMoreAttempts = MemoSearchAttemptCounter()
        let firstPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 2,
                    ctUTC: [2026, 91, 9, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 91, 9, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "第一页"
                )
            ],
            nextCursor: "cursor-2",
            hasMore: true,
            totalCount: 2
        )
        let secondPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 1,
                    ctUTC: [2026, 91, 8, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 91, 8, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "重试成功"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 2
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, pageSize, tag, cursor in
                await recorder.record(
                    MemoSearchRequestRecord(pageSize: pageSize, tag: tag, cursor: cursor)
                )

                if cursor == nil {
                    return firstPage
                }

                let attempt = await loadMoreAttempts.incrementAndGet()
                if attempt == 1 {
                    throw URLError(.cannotConnectToHost)
                }

                return secondPage
            }
        )
        store.accessToken = "access-token"

        await store.loadFirstPageReadingMemos()
        await store.loadMoreReadingMemos()

        #expect(store.readingMemos.map(\.content) == ["第一页"])
        #expect(store.readingMemosNextCursor == "cursor-2")
        #expect(store.readingMemosLoadMoreError == "网络不可用，请检查连接")
        #expect(store.isLoadingMoreReadingMemos == false)
        #expect(await recorder.records.count == 2)

        await store.loadMoreReadingMemos()

        #expect(await recorder.records.count == 2)

        await store.retryLoadMoreReadingMemos()

        #expect(store.readingMemos.map(\.content) == ["第一页", "重试成功"])
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingMoreReadingMemos == false)
        #expect(await recorder.records.count == 3)

        defaults.removePersistentDomain(forName: suiteName)
    }

    @Test @MainActor func staleLoadMoreResponseDoesNotOverwriteNewTagSelection() async {
        let suiteName = "SessionStoreTests.staleLoadMoreResponseDoesNotOverwriteNewTagSelection"
        let defaults = makeUserDefaults(suiteName: suiteName)
        let tokenStorage = SessionTokenStorage(userDefaults: defaults, key: "accessToken")
        let loadMoreGate = TaggedCursorMemoSearchGate()
        let staleLoadMoreKey = TaggedCursorMemoSearchRequestKey(tag: "写作", cursor: "cursor-2")
        let writingFirstPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 3,
                    ctUTC: [2026, 92, 9, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 92, 9, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "写作第一页"
                )
            ],
            nextCursor: "cursor-2",
            hasMore: true,
            totalCount: 2
        )
        let staleSecondPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 2,
                    ctUTC: [2026, 92, 8, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 92, 8, 0, 0, 0, 0, 0, 0],
                    tags: ["写作"],
                    content: "过期的第二页"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 2
        )
        let newerTagPage = MemoSearchPageDTO(
            items: [
                MemoDTO(
                    id: 1,
                    ctUTC: [2026, 93, 10, 0, 0, 0, 0, 0, 0],
                    mtUTC: [2026, 93, 10, 0, 0, 0, 0, 0, 0],
                    tags: ["方法"],
                    content: "方法第一页"
                )
            ],
            nextCursor: nil,
            hasMore: false,
            totalCount: 1
        )

        let store = SessionStore(
            configuration: AppConfiguration(apiBaseURL: AppConfiguration.defaultAPIBaseURL),
            tokenStorage: tokenStorage,
            fetchMemoSearchPage: { _, _, tag, cursor in
                switch (tag, cursor) {
                case ("写作", nil):
                    return writingFirstPage
                case ("方法", nil):
                    return newerTagPage
                case ("写作", "cursor-2"):
                    return await loadMoreGate.wait(for: staleLoadMoreKey)
                default:
                    Issue.record("Unexpected request for tag \(tag ?? "nil") / cursor \(cursor ?? "nil")")
                    return MemoSearchPageDTO(items: [], nextCursor: nil, hasMore: false, totalCount: 0)
                }
            }
        )
        store.accessToken = "access-token"
        store.selectedTag = "写作"

        await store.loadFirstPageReadingMemos()

        let loadMoreTask = Task {
            await store.loadMoreReadingMemos()
        }

        for _ in 0..<20 {
            if await loadMoreGate.isSuspended(for: staleLoadMoreKey) {
                break
            }

            await Task.yield()
        }

        store.selectedTag = "方法"
        await store.loadFirstPageReadingMemos()

        #expect(store.readingMemos.map(\.content) == ["方法第一页"])
        #expect(store.readingMemosNextCursor == nil)

        await loadMoreGate.resume(for: staleLoadMoreKey, with: staleSecondPage)
        await loadMoreTask.value

        #expect(store.selectedTag == "方法")
        #expect(store.readingMemos.map(\.content) == ["方法第一页"])
        #expect(store.readingMemosNextCursor == nil)
        #expect(store.readingMemosLoadMoreError == nil)
        #expect(store.isLoadingReadingMemos == false)
        #expect(store.isLoadingMoreReadingMemos == false)

        defaults.removePersistentDomain(forName: suiteName)
    }
}

private func makeUserDefaults(suiteName: String) -> UserDefaults {
    guard let defaults = UserDefaults(suiteName: suiteName) else {
        fatalError("Failed to create UserDefaults suite for \(suiteName)")
    }

    defaults.removePersistentDomain(forName: suiteName)
    return defaults
}

private actor MemoSearchGate {
    private var continuation: CheckedContinuation<MemoSearchPageDTO, Never>?

    var isSuspended: Bool {
        continuation != nil
    }

    func wait() async -> MemoSearchPageDTO {
        await withCheckedContinuation { continuation in
            self.continuation = continuation
        }
    }

    func resume(with page: MemoSearchPageDTO) {
        continuation?.resume(returning: page)
        continuation = nil
    }
}

private actor TaggedMemoSearchGate {
    private var continuations: [String?: CheckedContinuation<MemoSearchPageDTO, Never>] = [:]

    func isSuspended(for tag: String?) -> Bool {
        continuations[tag] != nil
    }

    func wait(for tag: String?) async -> MemoSearchPageDTO {
        await withCheckedContinuation { continuation in
            continuations[tag] = continuation
        }
    }

    func resume(for tag: String?, with page: MemoSearchPageDTO) {
        continuations[tag]?.resume(returning: page)
        continuations[tag] = nil
    }
}

private struct MemoSearchRequestRecord: Equatable, Sendable {
    let pageSize: Int
    let tag: String?
    let cursor: String?
}

private actor MemoSearchRequestRecorder {
    private(set) var records: [MemoSearchRequestRecord] = []

    func record(_ record: MemoSearchRequestRecord) {
        records.append(record)
    }
}

private actor MemoSearchAttemptCounter {
    private var value = 0

    func incrementAndGet() -> Int {
        value += 1
        return value
    }
}

private struct TaggedCursorMemoSearchRequestKey: Hashable, Sendable {
    let tag: String?
    let cursor: String?
}

private actor TaggedCursorMemoSearchGate {
    private var continuations: [TaggedCursorMemoSearchRequestKey: CheckedContinuation<MemoSearchPageDTO, Never>] = [:]

    func isSuspended(for key: TaggedCursorMemoSearchRequestKey) -> Bool {
        continuations[key] != nil
    }

    func wait(for key: TaggedCursorMemoSearchRequestKey) async -> MemoSearchPageDTO {
        await withCheckedContinuation { continuation in
            continuations[key] = continuation
        }
    }

    func resume(for key: TaggedCursorMemoSearchRequestKey, with page: MemoSearchPageDTO) {
        continuations[key]?.resume(returning: page)
        continuations[key] = nil
    }
}
