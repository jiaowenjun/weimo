import Foundation

struct MockAuthService: AuthService {
    func login(_ request: LoginRequest) async throws -> TokenResponse {
        TokenResponse(token: "mock-access-token", tokenType: "bearer")
    }
}

struct MockUserService: UserService {
    let user: CurrentUser

    init(user: CurrentUser = CurrentUser(username: "weimo-ui-test", nickname: "测试用户")) {
        self.user = user
    }

    func fetchCurrentUser() async throws -> CurrentUser {
        user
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
}

struct MockMemoService: MemoService {
    func search(_ request: MemoSearchRequestDTO) async throws -> MemoSearchPageDTO {
        var items = [
            MemoDTO(
                id: 2,
                ctUTC: [2026, 86, 8, 30, 0, 0, 0, 0, 0],
                mtUTC: [2026, 86, 20, 15, 0, 0, 0, 0, 0],
                tags: ["写作"],
                content: "学古汉语须一个字一个字地学，每个字都是一个小宇宙。汉字里有种原始的神性，把渺小的人心与无穷的自然（或曰天、道）相连通。当所有的注意力沉浸在一个字里，就通了自然，通了天地，通了神。而汉字简化的过程，就是汉字去神性的过程，当然也是去艺术性的过程。清朝训诂学的发展与篆隶书法的复兴，或许隐隐有通过恢复汉字的神性与艺术性，来凸显汉人主体意识的意思。看何绍基或吴昌硕的字，是一个字一个字地写，每个字自成一个小宇宙，一个笔画气象万千。"
            ),
            MemoDTO(
                id: 1,
                ctUTC: [2026, 87, 9, 30, 0, 0, 0, 0, 0],
                mtUTC: [2026, 87, 9, 30, 0, 0, 0, 0, 0],
                tags: ["随想"],
                content: """
                ## 武侠与江湖

                **武侠**是失败者的艺术，*江湖*是失败者的栖居所。这是为什么香港和台湾会产生**武侠小说**和武侠电影的原因。

                可含行内 `术语` 与 [延伸阅读](https://example.com)。

                - 金庸：大陆河山的想象
                - 古龙：都市孤独的投射
                - 梁羽生：旧文人的怀古

                > 侠之大者，为国为民。
                """
            ),
        ]

        if let tag = request.tag {
            items = items.filter { $0.tags.contains(tag) }
        }

        if let text = request.text {
            let query = text.contains.lowercased()
            items = items.filter { $0.content.lowercased().contains(query) }
        }

        return MemoSearchPageDTO(
            items: items,
            nextCursor: nil,
            hasMore: false,
            totalCount: items.count
        )
    }
}
