import Foundation

struct MockAuthService: AuthService {
    func register(_ request: RegisterRequest) async throws -> CurrentUser {
        let nickname = request.nickname?.trimmingCharacters(in: .whitespacesAndNewlines)
        return CurrentUser(
            username: request.username.trimmingCharacters(in: .whitespacesAndNewlines),
            nickname: nickname?.isEmpty == false ? nickname ?? request.username : request.username
        )
    }

    func login(_ request: LoginRequest) async throws -> TokenResponse {
        TokenResponse(token: "mock-access-token", tokenType: "bearer")
    }
}

struct MockUserService: UserService {
    let user: CurrentUser
    let stats: WorkspaceStats

    init(
        user: CurrentUser = CurrentUser(username: "weimo-ui-test", nickname: "测试用户"),
        stats: WorkspaceStats = WorkspaceStats(
            noteCount: 24,
            tagCount: 9,
            wordCount: 5_186,
            dailyNoteCount: [
                DailyNoteCountEntry(dayKey: 20260326, count: 1),
                DailyNoteCountEntry(dayKey: 20260327, count: 2),
                DailyNoteCountEntry(dayKey: 20260328, count: 0),
                DailyNoteCountEntry(dayKey: 20260329, count: 3),
                DailyNoteCountEntry(dayKey: 20260330, count: 2),
                DailyNoteCountEntry(dayKey: 20260331, count: 1),
                DailyNoteCountEntry(dayKey: 20260401, count: 4),
            ]
        )
    ) {
        self.user = user
        self.stats = stats
    }

    func fetchCurrentUser() async throws -> CurrentUser {
        user
    }

    func fetchStats() async throws -> WorkspaceStats {
        stats
    }
}

struct MockTagService: TagService {
    func fetchTagMeta() async throws -> TagTreeMetaDTO {
        TagTreeMetaDTO(
            label: "",
            tag: "",
            itemCount: 3,
            children: [
                TagTreeMetaDTO(label: "写作", tag: "写作", itemCount: 1, children: []),
                TagTreeMetaDTO(
                    label: "方法", tag: "方法", itemCount: 2,
                    children: [
                        TagTreeMetaDTO(label: "结构", tag: "方法/结构", itemCount: 1, children: []),
                    ]
                ),
            ]
        )
    }

    func rename(oldTag: String, newTag: String) async throws {
        _ = oldTag
        _ = newTag
    }
}

final class MockMemoService: MemoService {
    private var nextCreateId = 10_000
    private var userCreated: [MemoDTO] = []
    private var sampleItems: [MemoDTO] = [
        MemoDTO(
            id: 2,
            ctUTC: [2026, 86, 8, 30, 0, 0, 0, 0, 0],
            mtUTC: [2026, 86, 20, 15, 0, 0, 0, 0, 0],
            tags: ["写作"],
            content: """
            ## 字与心

            **学古汉语**须一个字一个字地学，每个字都是一个小宇宙。汉字里有种原始的神性，把渺小的人心与无穷的自然（或曰天、道）相连通；行内可标 `训诂`、`篆隶`，也可附 [书法史延伸阅读](https://example.com)。

            当所有的注意力沉浸在一个字里，就通了自然，通了天地，通了神。*而汉字简化的过程*，就是汉字去神性的过程，当然也是去艺术性的过程。

            1. 清朝训诂学的发展
            2. 篆隶书法的复兴

            > 看何绍基或吴昌硕的字，是一个字一个字地写，每个字自成一个小宇宙，一个笔画气象万千。
            """
        ),
        MemoDTO(
            id: 1,
            ctUTC: [2026, 87, 9, 30, 0, 0, 0, 0, 0],
            mtUTC: [2026, 87, 9, 30, 0, 0, 0, 0, 0],
            tags: ["随想"],
            content: """
            # 武侠与江湖

            **武侠**是失败者的艺术，*江湖*是失败者的栖居所。这是为什么香港和台湾会产生**武侠小说**和武侠电影的原因。~~旧式英雄叙事~~ 与当代都市孤独可以并存。

            行内：`术语`、[延伸阅读](https://example.com)、行内公式 $x + y = z$。

            块级公式：

            $$
            f(x) = \\sum_{n=0}^{\\infty} \\frac{f^{(n)}(a)}{n!}(x - a)^n
            $$

            ---

            ## 代表作家（列表）

            - **金庸**：大陆河山的想象
            - **古龙**：都市孤独的投射
            - **梁羽生**：旧文人的怀古

            ## 一句定调

            > 侠之大者，为国为民。

            ```text
            江湖不远，在字里行间。
            ```
            """
        ),
    ]

    func create(_ request: MemoCreateRequestDTO) async throws -> Int {
        let id = nextCreateId
        nextCreateId += 1
        let utc = [2026, 90, 15, 12, 0, 0, 0, 0, 0]
        userCreated.insert(
            MemoDTO(id: id, ctUTC: utc, mtUTC: utc, tags: request.tags, content: request.content),
            at: 0
        )
        return id
    }

    func update(id: Int, request: MemoUpdateRequestDTO) async throws -> Int {
        if let index = userCreated.firstIndex(where: { $0.id == id }) {
            let existing = userCreated[index]
            userCreated[index] = MemoDTO(
                id: existing.id,
                ctUTC: existing.ctUTC,
                mtUTC: [2026, 91, 9, 45, 0, 0, 0, 0, 0],
                tags: request.tags ?? existing.tags,
                content: request.content ?? existing.content
            )
            return id
        }

        if let index = sampleItems.firstIndex(where: { $0.id == id }) {
            let existing = sampleItems[index]
            sampleItems[index] = MemoDTO(
                id: existing.id,
                ctUTC: existing.ctUTC,
                mtUTC: [2026, 91, 9, 45, 0, 0, 0, 0, 0],
                tags: request.tags ?? existing.tags,
                content: request.content ?? existing.content
            )
            return id
        }

        throw AppError.notFound
    }

    func delete(id: Int) async throws -> Int {
        if let index = userCreated.firstIndex(where: { $0.id == id }) {
            userCreated.remove(at: index)
            return id
        }

        if let index = sampleItems.firstIndex(where: { $0.id == id }) {
            sampleItems.remove(at: index)
            return id
        }

        throw AppError.notFound
    }

    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        var items = userCreated + sampleItems

        if let tag = request.tag {
            items = items.filter { $0.tags.contains(tag) }
        }

        if let text = request.text {
            let query = text.contains.lowercased()
            items = items.filter { $0.content.lowercased().contains(query) }
        }

        if let createdAt = request.createdAt {
            items = items.filter { memo in
                guard let date = Self.parseUTCArray(memo.ctUTC) else {
                    return false
                }

                return createdAt.matches(date: date)
            }
        }

        return MemoSearchPageDTO(
            items: items,
            nextCursor: nil,
            hasMore: false,
            totalCount: items.count
        )
    }

    private static func parseUTCArray(_ arr: [Int]) -> Date? {
        guard arr.count >= 5 else { return nil }
        let year = arr[0]
        let ordinal = arr[1]
        let hour = arr[2]
        let minute = arr[3]
        let second = min(max(arr[4], 0), 59)
        let offsetHours = arr.count > 6 ? arr[6] : 0
        let offsetMinutes = arr.count > 7 ? arr[7] : 0
        let offsetSeconds = arr.count > 8 ? arr[8] : 0

        let calendar = Calendar(identifier: .gregorian)
        guard (1...366).contains(ordinal) else { return nil }
        guard let januaryFirst = calendar.date(
            from: DateComponents(calendar: calendar, year: year, month: 1, day: 1)
        ) else {
            return nil
        }
        guard let civilDate = calendar.date(byAdding: .day, value: ordinal - 1, to: januaryFirst) else {
            return nil
        }

        var components = calendar.dateComponents([.year, .month, .day], from: civilDate)
        components.calendar = calendar
        components.timeZone = TimeZone(
            secondsFromGMT: offsetHours * 3600 + offsetMinutes * 60 + offsetSeconds
        )
        components.hour = hour
        components.minute = minute
        components.second = second
        return calendar.date(from: components)
    }
}
