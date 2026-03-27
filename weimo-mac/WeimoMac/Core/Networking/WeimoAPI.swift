import Foundation

@MainActor
protocol WeimoServicing {
    func login(username: String, password: String) async throws
    func getCurrentUser() async throws -> UserView
    func getStats() async throws -> Stats
    func getTagTree() async throws -> TagTree
    func searchMemos(query: MemoSearchQuery, cursor: String?, pageSize: Int) async throws -> MemoSearchPage
    func getMemos(ids: [MemoID]) async throws -> [Memo]
    func createMemo(payload: MemoPayload) async throws -> MemoID
    func updateMemo(id: MemoID, payload: MemoUpdatePayload) async throws -> MemoID
    func deleteMemo(id: MemoID) async throws -> MemoID
}

enum APIError: LocalizedError, Equatable {
    case invalidBaseURL
    case invalidResponse
    case decodingFailed
    case unauthorized
    case httpStatus(Int, String)
    case network(String)

    var errorDescription: String? {
        switch self {
        case .invalidBaseURL:
            return "服务器地址无效，请到设置里检查。"
        case .invalidResponse:
            return "服务端返回了无法识别的响应。"
        case .decodingFailed:
            return "返回数据格式与客户端预期不一致。"
        case .unauthorized:
            return "登录状态已失效，请重新登录。"
        case let .httpStatus(status, message):
            return message.isEmpty ? "请求失败（\(status)）" : message
        case let .network(message):
            return message
        }
    }
}

private struct EmptyResponse: Decodable {}

@MainActor
final class WeimoAPI: WeimoServicing {
    private let sessionStore: SessionStore
    private let session: URLSession
    private let baseURLProvider: () -> String
    private let decoder = JSONDecoder()
    private let encoder = JSONEncoder()
    private var refreshTask: Task<String?, Never>?

    init(
        sessionStore: SessionStore,
        baseURLProvider: @escaping () -> String = {
            AppSettings.load().serverBaseURL
        },
        session: URLSession? = nil
    ) {
        self.sessionStore = sessionStore
        self.baseURLProvider = baseURLProvider

        if let session {
            self.session = session
        } else {
            let configuration = URLSessionConfiguration.default
            configuration.httpShouldSetCookies = true
            configuration.httpCookieAcceptPolicy = .always
            configuration.httpCookieStorage = .shared
            self.session = URLSession(configuration: configuration)
        }
    }

    func login(username: String, password: String) async throws {
        let body = try encode(["username": username, "password": password])
        let response: TokenResponse = try await request(
            endpoint: "/auth/login",
            method: "POST",
            body: body,
            requiresAuth: false,
            retryOnUnauthorized: false
        )
        sessionStore.setAccessToken(response.token)
    }

    func getCurrentUser() async throws -> UserView {
        try await request(endpoint: "/me")
    }

    func getStats() async throws -> Stats {
        try await request(endpoint: "/me/stats")
    }

    func getTagTree() async throws -> TagTree {
        try await request(endpoint: "/tag/meta")
    }

    func searchMemos(query: MemoSearchQuery, cursor: String?, pageSize: Int) async throws -> MemoSearchPage {
        let body = try encode(
            MemoSearchRequestPayload(
                tag: query.tag,
                createdAt: query.createdAt,
                text: query.text,
                cursor: cursor,
                pageSize: pageSize
            )
        )
        let page: MemoSearchPageResponse = try await request(
            endpoint: "/memo/search",
            method: "POST",
            body: body
        )
        return page.page
    }

    func getMemos(ids: [MemoID]) async throws -> [Memo] {
        guard !ids.isEmpty else { return [] }

        let body = try encode(ids)
        let dtos: [MemoDTO] = try await request(
            endpoint: "/memo/batch",
            method: "POST",
            body: body
        )
        return dtos.map(\.memo).sorted { left, right in
            if left.createdAt == right.createdAt {
                return left.id > right.id
            }
            return left.createdAt > right.createdAt
        }
    }

    func createMemo(payload: MemoPayload) async throws -> MemoID {
        try await request(
            endpoint: "/memo",
            method: "POST",
            body: try encode(payload)
        )
    }

    func updateMemo(id: MemoID, payload: MemoUpdatePayload) async throws -> MemoID {
        try await request(
            endpoint: "/memo/\(id)",
            method: "PUT",
            body: try encode(payload)
        )
    }

    func deleteMemo(id: MemoID) async throws -> MemoID {
        try await request(endpoint: "/memo/\(id)", method: "DELETE")
    }

    private func request<Response: Decodable>(
        endpoint: String,
        method: String = "GET",
        body: Data? = nil,
        requiresAuth: Bool = true,
        retryOnUnauthorized: Bool = true
    ) async throws -> Response {
        let urls = candidateBaseURLs()
        guard !urls.isEmpty else { throw APIError.invalidBaseURL }

        var lastError: Error = APIError.invalidBaseURL

        for (index, baseURL) in urls.enumerated() {
            do {
                return try await performRequest(
                    baseURL: baseURL,
                    endpoint: endpoint,
                    method: method,
                    body: body,
                    requiresAuth: requiresAuth,
                    retryOnUnauthorized: retryOnUnauthorized
                )
            } catch let error as APIError {
                lastError = error

                if case let .httpStatus(status, _) = error, status == 404, index < urls.count - 1 {
                    continue
                }

                throw error
            } catch {
                lastError = error
            }
        }

        throw lastError
    }

    private func performRequest<Response: Decodable>(
        baseURL: URL,
        endpoint: String,
        method: String,
        body: Data?,
        requiresAuth: Bool,
        retryOnUnauthorized: Bool
    ) async throws -> Response {
        let url = baseURL.appending(path: endpoint.trimmingCharacters(in: CharacterSet(charactersIn: "/")))
        var request = URLRequest(url: url)
        request.httpMethod = method
        request.httpBody = body

        if body != nil {
            request.setValue("application/json", forHTTPHeaderField: "Content-Type")
        }

        if requiresAuth, let token = sessionStore.accessToken {
            request.setValue("Bearer \(token)", forHTTPHeaderField: "Authorization")
        }

        let data: Data
        let response: URLResponse

        do {
            (data, response) = try await session.data(for: request)
        } catch {
            throw APIError.network(error.localizedDescription)
        }

        guard let httpResponse = response as? HTTPURLResponse else {
            throw APIError.invalidResponse
        }

        switch httpResponse.statusCode {
        case 200 ..< 300:
            if Response.self == EmptyResponse.self {
                return EmptyResponse() as! Response
            }

            do {
                return try decoder.decode(Response.self, from: data)
            } catch {
                throw APIError.decodingFailed
            }
        case 401:
            guard retryOnUnauthorized else {
                sessionStore.clear()
                throw APIError.unauthorized
            }

            if await refreshAccessToken() != nil {
                return try await performRequest(
                    baseURL: baseURL,
                    endpoint: endpoint,
                    method: method,
                    body: body,
                    requiresAuth: requiresAuth,
                    retryOnUnauthorized: false
                )
            }

            sessionStore.clear()
            throw APIError.unauthorized
        default:
            let message = parseErrorMessage(from: data)
            throw APIError.httpStatus(httpResponse.statusCode, message)
        }
    }

    private func refreshAccessToken() async -> String? {
        if let refreshTask {
            return await refreshTask.value
        }

        let task = Task<String?, Never> { @MainActor in
            defer { self.refreshTask = nil }

            do {
                let response: TokenResponse = try await self.request(
                    endpoint: "/auth/refresh",
                    method: "POST",
                    requiresAuth: false,
                    retryOnUnauthorized: false
                )
                self.sessionStore.setAccessToken(response.token)
                return response.token
            } catch {
                self.sessionStore.clear()
                return nil
            }
        }

        refreshTask = task
        return await task.value
    }

    private func candidateBaseURLs() -> [URL] {
        let raw = baseURLProvider().trimmingCharacters(in: .whitespacesAndNewlines)
        let primary = raw.isEmpty ? AppSettings.defaultServerBaseURL : raw
        var candidates = [primary]

        let sanitizedPrimary = primary.hasSuffix("/") ? String(primary.dropLast()) : primary
        if sanitizedPrimary.hasSuffix("/api") {
            candidates.append(String(sanitizedPrimary.dropLast(4)))
        }

        var unique: [URL] = []
        for candidate in candidates {
            guard let url = URL(string: candidate) else { continue }
            if unique.contains(where: { $0.absoluteString == url.absoluteString }) { continue }
            unique.append(url)
        }
        return unique
    }

    private func parseErrorMessage(from data: Data) -> String {
        if let string = String(data: data, encoding: .utf8)?
            .trimmingCharacters(in: .whitespacesAndNewlines),
           !string.isEmpty {
            if string.hasPrefix("{"),
               let object = try? JSONSerialization.jsonObject(with: data) as? [String: Any] {
                if let detail = object["detail"] as? String, !detail.isEmpty {
                    return detail
                }
                if let message = object["message"] as? String, !message.isEmpty {
                    return message
                }
            }
            return string
        }
        return ""
    }

    private func encode<T: Encodable>(_ value: T) throws -> Data {
        do {
            return try encoder.encode(value)
        } catch {
            throw APIError.network("请求编码失败：\(error.localizedDescription)")
        }
    }
}

@MainActor
final class MockWeimoService: WeimoServicing {
    private let sessionStore: SessionStore
    private let demoUser = UserView(username: "demo", nickname: "演示用户")
    private var memos: [Memo]

    init(sessionStore: SessionStore, startsAuthenticated: Bool, memoCount: Int = 12) {
        self.sessionStore = sessionStore
        self.memos = MockWeimoService.seedMemos(count: memoCount)

        if startsAuthenticated {
            sessionStore.setAccessToken("ui-test-token")
        }
    }

    func login(username: String, password: String) async throws {
        guard !username.isEmpty, !password.isEmpty else {
            throw APIError.httpStatus(401, "请输入用户名和密码。")
        }
        sessionStore.setAccessToken("mock-access-token")
    }

    func getCurrentUser() async throws -> UserView {
        try ensureAuthenticated()
        return demoUser
    }

    func getStats() async throws -> Stats {
        try ensureAuthenticated()

        let uniqueTags = Set(memos.flatMap(\.tags))
        let wordCount = memos.reduce(0) { partial, memo in
            partial + memo.content.count
        }

        var map: [Int: Int] = [:]
        let formatter = DateFormatter()
        formatter.dateFormat = "yyyyMMdd"

        for memo in memos {
            let value = Int(formatter.string(from: memo.createdAt)) ?? 0
            map[value, default: 0] += 1
        }

        return Stats(
            noteCount: memos.count,
            tagCount: uniqueTags.count,
            wordCount: wordCount,
            dailyNoteCount: map
                .map { DailyNoteCountEntry(dateValue: $0.key, count: $0.value) }
                .sorted { $0.dateValue < $1.dateValue }
        )
    }

    func getTagTree() async throws -> TagTree {
        try ensureAuthenticated()

        var root = TagNodeBuilder(label: "root", tag: "")
        for memo in memos {
            for tag in memo.tags {
                root.insert(path: tag.split(separator: "/").map(String.init), fullTag: tag)
            }
        }

        return root.asTree()
    }

    func searchMemos(query: MemoSearchQuery, cursor: String?, pageSize: Int) async throws -> MemoSearchPage {
        try ensureAuthenticated()
        let filtered = filteredMemos(query: query)
        let startIndex: Int
        if let cursor, let cursorID = Int(cursor) {
            startIndex = filtered.firstIndex(where: { $0.id == cursorID }).map { $0 + 1 } ?? filtered.count
        } else {
            startIndex = 0
        }
        let items = Array(filtered.dropFirst(startIndex).prefix(pageSize))
        let hasMore = startIndex + items.count < filtered.count
        return MemoSearchPage(
            items: items,
            nextCursor: hasMore ? items.last.map { String($0.id) } : nil,
            hasMore: hasMore,
            totalCount: filtered.count
        )
    }

    func getMemos(ids: [MemoID]) async throws -> [Memo] {
        try ensureAuthenticated()
        let idSet = Set(ids)
        return memos.filter { idSet.contains($0.id) }.sorted {
            if $0.createdAt == $1.createdAt {
                return $0.id > $1.id
            }
            return $0.createdAt > $1.createdAt
        }
    }

    func createMemo(payload: MemoPayload) async throws -> MemoID {
        try ensureAuthenticated()
        let newID = (memos.map(\.id).max() ?? 0) + 1
        let now = Date()
        let memo = Memo(id: newID, createdAt: now, updatedAt: now, tags: payload.tags, content: payload.content)
        memos.insert(memo, at: 0)
        return newID
    }

    func updateMemo(id: MemoID, payload: MemoUpdatePayload) async throws -> MemoID {
        try ensureAuthenticated()
        guard let index = memos.firstIndex(where: { $0.id == id }) else {
            throw APIError.httpStatus(404, "笔记不存在。")
        }

        let current = memos[index]
        memos[index] = Memo(
            id: current.id,
            createdAt: current.createdAt,
            updatedAt: Date(),
            tags: payload.tags ?? current.tags,
            content: payload.content ?? current.content
        )
        return id
    }

    func deleteMemo(id: MemoID) async throws -> MemoID {
        try ensureAuthenticated()
        memos.removeAll { $0.id == id }
        return id
    }

    private func ensureAuthenticated() throws {
        guard sessionStore.isAuthenticated else {
            throw APIError.unauthorized
        }
    }

    private func filteredMemos(query: MemoSearchQuery) -> [Memo] {
        memos.filter { memo in
            let tagMatch: Bool = {
                guard let tag = query.tag, !tag.isEmpty else { return true }
                return memo.tags.contains(where: { memoTag in
                    memoTag == tag || memoTag.hasPrefix("\(tag)/")
                })
            }()

            let textMatch: Bool = {
                guard let text = query.text?.contains, !text.isEmpty else { return true }
                return memo.content.localizedCaseInsensitiveContains(text)
            }()

            let dateMatch: Bool = {
                guard let filter = query.createdAt else { return true }
                return filter.matches(date: memo.createdAt)
            }()

            return tagMatch && textMatch && dateMatch
        }
        .sorted {
            if $0.createdAt == $1.createdAt {
                return $0.id > $1.id
            }
            return $0.createdAt > $1.createdAt
        }
    }

    private static func seedMemos(count: Int = 12) -> [Memo] {
        let calendar = Calendar(identifier: .gregorian)

        func makeDate(year: Int, month: Int, day: Int, hour: Int, minute: Int) -> Date {
            calendar.date(
                from: DateComponents(year: year, month: month, day: day, hour: hour, minute: minute)
            ) ?? Date()
        }

        let baseMemos = [
            Memo(
                id: 8,
                createdAt: makeDate(year: 2026, month: 3, day: 27, hour: 9, minute: 10),
                updatedAt: makeDate(year: 2026, month: 3, day: 27, hour: 9, minute: 10),
                tags: ["项目/weimo/mac", "工作/规划/季度"],
                content: """
                继续把标签树改成更贴近桌面端的 outline 交互。

                - 单行选中
                - 自动展开祖先节点
                - 保持 glass 外壳
                """
            ),
            Memo(
                id: 7,
                createdAt: makeDate(year: 2026, month: 3, day: 27, hour: 8, minute: 25),
                updatedAt: makeDate(year: 2026, month: 3, day: 27, hour: 8, minute: 25),
                tags: ["项目/weimo/设计", "工作/规划/周会"],
                content: "把侧边栏结构压紧一点，避免标签树在窄栏里显得松散。"
            ),
            Memo(
                id: 6,
                createdAt: makeDate(year: 2026, month: 3, day: 27, hour: 7, minute: 40),
                updatedAt: makeDate(year: 2026, month: 3, day: 27, hour: 7, minute: 40),
                tags: ["项目/weimo/性能", "工作/研发/SwiftUI"],
                content: "需要减少标签切换时的整树重绘，把可见节点扁平化。"
            ),
            Memo(
                id: 5,
                createdAt: makeDate(year: 2026, month: 3, day: 27, hour: 7, minute: 5),
                updatedAt: makeDate(year: 2026, month: 3, day: 27, hour: 7, minute: 5),
                tags: ["项目/weimo/交互", "工作/研发/Bugfix"],
                content: "修一下父节点筛选和展开手势互相打架的问题。"
            ),
            Memo(
                id: 4,
                createdAt: makeDate(year: 2026, month: 3, day: 26, hour: 23, minute: 15),
                updatedAt: makeDate(year: 2026, month: 3, day: 26, hour: 23, minute: 15),
                tags: ["学习/SwiftUI/性能", "学习/SwiftUI"],
                content: "List(selection:) 在 macOS 上更适合承接原生树形选择态。"
            ),
            Memo(
                id: 3,
                createdAt: makeDate(year: 2026, month: 3, day: 26, hour: 22, minute: 0),
                updatedAt: makeDate(year: 2026, month: 3, day: 26, hour: 22, minute: 0),
                tags: ["工作/规划", "项目/weimo"],
                content: """
                继续把 Mac 原生客户端的工作台走通。

                - 登录
                - 搜索
                - 统计热力图
                """
            ),
            Memo(
                id: 2,
                createdAt: makeDate(year: 2026, month: 3, day: 25, hour: 9, minute: 30),
                updatedAt: makeDate(year: 2026, month: 3, day: 25, hour: 9, minute: 30),
                tags: ["学习/SwiftUI", "学习/SwiftUI/模式"],
                content: "NavigationSplitView + searchable 在桌面端的手感比 Web 版更直接。"
            ),
            Memo(
                id: 1,
                createdAt: makeDate(year: 2026, month: 3, day: 18, hour: 18, minute: 45),
                updatedAt: makeDate(year: 2026, month: 3, day: 18, hour: 18, minute: 45),
                tags: ["生活/回顾", "生活/回顾/周末"],
                content: "晚上整理了一下近期的笔记体系，准备把标签结构再细化一点。"
            ),
        ]

        guard count > baseMemos.count else {
            return Array(baseMemos.prefix(max(count, 0)))
        }

        let extraCount = count - baseMemos.count
        let archiveStartDate = makeDate(year: 2026, month: 3, day: 17, hour: 20, minute: 0)
        let extraMemos = (0..<extraCount).map { offset in
            let id = baseMemos.count + offset + 1
            let createdAt = calendar.date(byAdding: .day, value: -offset, to: archiveStartDate) ?? archiveStartDate
            let tagGroup = offset % 3

            return Memo(
                id: id,
                createdAt: createdAt,
                updatedAt: createdAt,
                tags: ["归档/演示\(tagGroup)", "项目/weimo"],
                content: """
                演示分页笔记 #\(id)

                这条数据用于覆盖更长的工作台列表，验证接近底部时的自动续页行为。
                """
            )
        }

        return baseMemos + extraMemos
    }
}

private struct TagNodeBuilder {
    var label: String
    var tag: String
    var itemCount: Int = 0
    var children: [String: TagNodeBuilder] = [:]

    mutating func insert(path: [String], fullTag: String) {
        guard let head = path.first else {
            itemCount += 1
            return
        }

        var child = children[head] ?? TagNodeBuilder(
            label: head,
            tag: tag.isEmpty ? head : "\(tag)/\(head)"
        )
        child.insert(path: Array(path.dropFirst()), fullTag: fullTag)
        children[head] = child
        itemCount += 1
    }

    func asTree() -> TagTree {
        TagTree(
            label: label,
            tag: tag,
            itemCount: itemCount,
            children: children.values.sorted { $0.tag < $1.tag }.map { $0.asTree() }
        )
    }
}
