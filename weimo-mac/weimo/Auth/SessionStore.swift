//
//  SessionStore.swift
//  weimo
//
//  Created by Codex on 2026/3/28.
//

import Foundation
import Observation

@MainActor
@Observable
final class SessionStore {
    private static let readingMemoPageSize = 8

    var accessToken: String?
    var currentUser: CurrentUser?
    var selectedTag = ""
    var tagTreeRoots: [TagTreeNode] = []
    var readingMemos: [ReadingMemo] = []
    var readingMemosNextCursor: String?
    var isLoggingIn = false
    var isRestoringSession = false
    var isLoadingTagTree = false
    var isLoadingReadingMemos = false
    var isLoadingMoreReadingMemos = false
    var loginError: String?
    var tagTreeError: String?
    var readingMemosError: String?
    var readingMemosLoadMoreError: String?
    var didAttemptRestore: Bool

    @ObservationIgnored private let configuration: AppConfiguration
    @ObservationIgnored private let tokenStorage: SessionTokenStorage
    @ObservationIgnored private let loginRequest: (LoginRequest) async throws -> TokenResponse
    @ObservationIgnored private let fetchCurrentUser: (String) async throws -> CurrentUser
    @ObservationIgnored private let fetchTagMeta: (String) async throws -> TagTreeMetaDTO
    @ObservationIgnored private let fetchMemoSearchPage: (String, Int, String?, String?) async throws -> MemoSearchPageDTO
    @ObservationIgnored private var readingMemoRequestGeneration = 0

    convenience init() {
        self.init(
            configuration: AppConfiguration(),
            tokenStorage: SessionTokenStorage()
        )
    }

    convenience init(configuration: AppConfiguration) {
        self.init(
            configuration: configuration,
            tokenStorage: SessionTokenStorage()
        )
    }

    init(
        configuration: AppConfiguration,
        tokenStorage: SessionTokenStorage,
        loginRequest: ((LoginRequest) async throws -> TokenResponse)? = nil,
        fetchCurrentUser: ((String) async throws -> CurrentUser)? = nil,
        fetchTagMeta: ((String) async throws -> TagTreeMetaDTO)? = nil,
        fetchMemoSearchPage: ((String, Int, String?, String?) async throws -> MemoSearchPageDTO)? = nil
    ) {
        self.configuration = configuration
        self.tokenStorage = tokenStorage

        let apiClient = AuthAPIClient(baseURL: configuration.apiBaseURL)
        let memoAPIClient = MemoAPIClient(baseURL: configuration.apiBaseURL)
        self.loginRequest = loginRequest ?? { request in
            try await apiClient.login(request)
        }
        self.fetchCurrentUser = fetchCurrentUser ?? { token in
            try await apiClient.fetchCurrentUser(token: token)
        }
        self.fetchTagMeta = fetchTagMeta ?? { token in
            try await apiClient.fetchTagMeta(token: token)
        }
        self.fetchMemoSearchPage = fetchMemoSearchPage ?? { token, pageSize, tag, cursor in
            try await memoAPIClient.searchMemos(
                token: token,
                pageSize: pageSize,
                tag: tag,
                cursor: cursor
            )
        }

        if configuration.usesMockAuthentication {
            accessToken = AppConfiguration.mockAccessToken
            currentUser = configuration.mockUser
            tagTreeRoots = TagTreeNode.sampleTree
            readingMemos = ReadingMemo.samples
            didAttemptRestore = true
        } else {
            didAttemptRestore = false
        }
    }

    func login(username: String, password: String) async {
        guard !isLoggingIn else {
            return
        }

        didAttemptRestore = true
        loginError = nil

        let trimmedUsername = username.trimmingCharacters(in: .whitespacesAndNewlines)
        guard !trimmedUsername.isEmpty else {
            loginError = "请填写用户名"
            return
        }

        guard !password.isEmpty else {
            loginError = "请填写密码"
            return
        }

        isLoggingIn = true
        defer { isLoggingIn = false }

        do {
            let tokenResponse = try await loginRequest(
                LoginRequest(username: trimmedUsername, password: password)
            )
            let user = try await fetchCurrentUser(tokenResponse.token)
            accessToken = tokenResponse.token
            currentUser = user
            persistTokenIfNeeded(tokenResponse.token)
            async let tagTreeLoad: Void = loadTagTree(for: tokenResponse.token)
            async let readingMemoLoad: Void = loadFirstPageReadingMemos(for: tokenResponse.token)
            await tagTreeLoad
            await readingMemoLoad
        } catch {
            clearAuthenticationState(shouldClearPersistedToken: shouldUsePersistentStorage)
            loginError = authUserMessage(from: error, fallback: "登录失败")
        }
    }

    func logout() {
        clearAuthenticationState(shouldClearPersistedToken: shouldUsePersistentStorage)
        loginError = nil
    }

    func clearLoginError() {
        loginError = nil
    }

    func selectTag(_ path: String) {
        selectedTag = normalizedSelectedTag(from: path)

        Task {
            await loadFirstPageReadingMemos()
        }
    }

    func restoreSessionIfNeeded() async {
        guard !didAttemptRestore else {
            return
        }

        didAttemptRestore = true
        loginError = nil

        guard shouldUsePersistentStorage, let token = tokenStorage.loadToken() else {
            return
        }

        isRestoringSession = true
        defer { isRestoringSession = false }

        do {
            let user = try await fetchCurrentUser(token)
            accessToken = token
            currentUser = user
            async let tagTreeLoad: Void = loadTagTree(for: token)
            async let readingMemoLoad: Void = loadFirstPageReadingMemos(for: token)
            await tagTreeLoad
            await readingMemoLoad
        } catch {
            clearAuthenticationState(shouldClearPersistedToken: true)
        }
    }

    func loadTagTree(for token: String? = nil) async {
        if configuration.usesMockAuthentication {
            tagTreeRoots = TagTreeNode.sampleTree
            tagTreeError = nil
            isLoadingTagTree = false
            return
        }

        guard let resolvedToken = token ?? accessToken else {
            tagTreeRoots = []
            tagTreeError = nil
            isLoadingTagTree = false
            return
        }

        isLoadingTagTree = true
        tagTreeError = nil

        do {
            let root = try await fetchTagMeta(resolvedToken)
            guard accessToken == resolvedToken else {
                return
            }

            tagTreeRoots = TagTreeNode.sidebarRoots(from: root)
        } catch {
            guard accessToken == resolvedToken else {
                return
            }

            tagTreeRoots = []
            tagTreeError = authUserMessage(from: error, fallback: "标签加载失败")
        }

        guard accessToken == resolvedToken else {
            return
        }

        isLoadingTagTree = false
    }

    func loadFirstPageReadingMemos(for token: String? = nil) async {
        let requestGeneration = beginReadingMemoRequest()
        resetReadingMemoPaginationState()

        if configuration.usesMockAuthentication {
            guard isCurrentReadingMemoRequest(requestGeneration) else {
                return
            }

            readingMemos = ReadingMemo.samples
            readingMemosError = nil
            isLoadingReadingMemos = false
            return
        }

        guard let resolvedToken = token ?? accessToken else {
            guard isCurrentReadingMemoRequest(requestGeneration) else {
                return
            }

            readingMemos = []
            readingMemosError = nil
            isLoadingReadingMemos = false
            return
        }

        let normalizedTag = normalizedSelectedTagValue
        isLoadingReadingMemos = true
        readingMemosError = nil

        do {
            let page = try await fetchMemoSearchPage(
                resolvedToken,
                Self.readingMemoPageSize,
                normalizedTag,
                nil
            )
            guard isCurrentReadingMemoRequest(requestGeneration, token: resolvedToken) else {
                return
            }

            readingMemos = page.items.map(ReadingMemo.init(dto:))
            readingMemosNextCursor = page.nextCursor
        } catch {
            guard isCurrentReadingMemoRequest(requestGeneration, token: resolvedToken) else {
                return
            }

            readingMemos = []
            readingMemosNextCursor = nil
            readingMemosError = authUserMessage(from: error, fallback: "笔记加载失败")
        }

        guard isCurrentReadingMemoRequest(requestGeneration, token: resolvedToken) else {
            return
        }

        isLoadingReadingMemos = false
    }

    var hasMoreReadingMemos: Bool {
        readingMemosNextCursor != nil
    }

    func loadMoreReadingMemos() async {
        guard
            !isLoadingReadingMemos,
            !isLoadingMoreReadingMemos,
            readingMemosLoadMoreError == nil,
            let resolvedToken = accessToken,
            let cursor = readingMemosNextCursor
        else {
            return
        }

        let requestGeneration = readingMemoRequestGeneration
        let normalizedTag = normalizedSelectedTagValue
        isLoadingMoreReadingMemos = true

        do {
            let page = try await fetchMemoSearchPage(
                resolvedToken,
                Self.readingMemoPageSize,
                normalizedTag,
                cursor
            )
            guard isCurrentReadingMemoRequest(requestGeneration, token: resolvedToken) else {
                return
            }

            readingMemos.append(contentsOf: page.items.map(ReadingMemo.init(dto:)))
            readingMemosNextCursor = page.nextCursor
            readingMemosLoadMoreError = nil
        } catch {
            guard isCurrentReadingMemoRequest(requestGeneration, token: resolvedToken) else {
                return
            }

            readingMemosLoadMoreError = authUserMessage(from: error, fallback: "加载更多失败")
        }

        guard isCurrentReadingMemoRequest(requestGeneration, token: resolvedToken) else {
            return
        }

        isLoadingMoreReadingMemos = false
    }

    func retryLoadMoreReadingMemos() async {
        readingMemosLoadMoreError = nil
        await loadMoreReadingMemos()
    }

    private var shouldUsePersistentStorage: Bool {
        !configuration.usesMockAuthentication
    }

    private func persistTokenIfNeeded(_ token: String) {
        guard shouldUsePersistentStorage else {
            return
        }

        tokenStorage.save(token: token)
    }

    private func clearAuthenticationState(shouldClearPersistedToken: Bool) {
        accessToken = nil
        currentUser = nil
        selectedTag = ""
        tagTreeRoots = []
        readingMemos = []
        readingMemosNextCursor = nil
        isLoadingTagTree = false
        isLoadingReadingMemos = false
        isLoadingMoreReadingMemos = false
        tagTreeError = nil
        readingMemosError = nil
        readingMemosLoadMoreError = nil
        readingMemoRequestGeneration += 1

        guard shouldClearPersistedToken else {
            return
        }

        tokenStorage.clear()
    }

    private var normalizedSelectedTagValue: String? {
        let trimmedTag = selectedTag.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmedTag.isEmpty ? nil : trimmedTag
    }

    private func normalizedSelectedTag(from path: String) -> String {
        let trimmedPath = path.trimmingCharacters(in: .whitespacesAndNewlines)
        return trimmedPath.isEmpty ? "" : trimmedPath
    }

    private func beginReadingMemoRequest() -> Int {
        readingMemoRequestGeneration += 1
        return readingMemoRequestGeneration
    }

    private func resetReadingMemoPaginationState() {
        readingMemosNextCursor = nil
        isLoadingMoreReadingMemos = false
        readingMemosLoadMoreError = nil
    }

    private func isCurrentReadingMemoRequest(_ generation: Int, token: String? = nil) -> Bool {
        guard readingMemoRequestGeneration == generation else {
            return false
        }

        guard let token else {
            return true
        }

        return accessToken == token
    }
}
