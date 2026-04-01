# weimo-server 重构现状总览

> 基于 2026-04-01 当前源码整理。本文档只回答三件事：当前代码的现状、当前主要问题、下一步重构的主要任务。

## 1. 一句话结论

`weimo-server` 已经处在“功能面基本齐全，但服务层 / 存储层耦合和运行代价需要尽快收口”的阶段：

- 认证、用户、memo、tag、stats 已经形成可用 API 面
- 主要复杂度集中在全局锁、全量扫描 / 重算、文件存储生命周期和 API 契约粗糙度
- 下一步不适合推倒重来，更适合先在当前单体 + 文件存储结构上整理边界，再决定是否继续演进底层存储

## 2. 当前代码现状


| 项目     | 现状                                                                                                                                                                                                                                                             |
| ------ | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 运行栈    | Rust `2024` edition + Axum + Tokio                                                                                                                                                                                                                             |
| 服务入口   | `[main.rs](../src/main.rs)` 负责加载 JWT secret、创建 `[AppState](../src/routers/state.rs)`、注册路由并监听 `0.0.0.0:8000`                                                                                                                                                    |
| 路由面    | `health / auth / me / memo / tag` 共 5 组路由，当前总计 15 个 HTTP 端点                                                                                                                                                                                                    |
| 存储实现   | `[MdDb](../src/data/db/driver/md.rs)` = `users.json` + `<username>/*.md` + `.jwt_secret`                                                                                                                                                                       |
| 状态模型   | `[AppState](../src/routers/state.rs)` 通过 `Arc<Mutex<DataManager<U, M>>>` 持有共享状态，所有 handler 都经由这条链路访问数据                                                                                                                                                         |
| 启动行为   | `[DataManager::new()](../src/data/dm.rs)` 启动时会为每个用户构建 `MemoManager`、标签树和统计缓存                                                                                                                                                                                   |
| 搜索路径   | `TagTree candidate -> MemoDb.search_ids() -> Db.get_memos() -> MemoSearchRequest.paginate()`，也就是先拿到全部命中 memo，再做分页                                                                                                                                              |
| 源码规模   | `31` 个 Rust 源文件，合计 `5973` 行；其中 `data/` `22` 个文件，`routers/` `7` 个文件                                                                                                                                                                                             |
| 测试基线   | 当前有 `120` 个测试；2026-04-01 当日已验证 `cargo test -p weimo-server` 通过                                                                                                                                                                                                 |
| 当前热点文件 | `[data/tagtree/tags.rs](../src/data/tagtree/tags.rs)` `1122` 行、`[data/db/memo/md.rs](../src/data/db/memo/md.rs)` `798` 行、`[data/models/memo.rs](../src/data/models/memo.rs)` `626` 行、`[data/models/memo_search.rs](../src/data/models/memo_search.rs)` `477` 行 |


当前已经可以明确的事实：

- 当前只有一个真正落地的后端存储实现：`[MdDb](../src/data/db/driver/md.rs)`
- 路由层虽然已经按 `auth / me / memo / tag` 分组，但服务编排仍主要集中在 `[DataManager](../src/data/dm.rs)`
- 当前 repo 内仍有不少“嵌在 `src/` 里的说明文档”，其中部分内容已经和最新实现漂移，后续应以 `weimo-server/docs/` 为主

## 3. 当前主要问题


| 问题           | 当前表现                                                                                                                                                                                             | 影响                                             |
| ------------ | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ | ---------------------------------------------- |
| 全局并发瓶颈       | `[AppState](../src/routers/state.rs)` 把整个 `[DataManager](../src/data/dm.rs)` 包在同一个 `Mutex` 里，很多方法在持锁状态下继续执行异步文件 I/O                                                                              | 请求会被串行化，后续很难自然拆出“只读 / 写入”路径，也不利于按用户隔离并发        |
| 读写代价过粗       | `[Stats::build()](../src/data/models/stats.rs)` 会在 create / update / delete / rename tag 后反复全量重算；`[TagTree::upd_tag_and_save()](../src/data/tagtree/tags.rs)` 会逐条回写受影响 memo；搜索路径会在分页前先把全部命中项物化出来 | 普通写操作和搜索都带着明显的 O(n) 成本，数据量一上来就会放大延迟            |
| 存储生命周期不完整    | `[DataManager::delete_user()](../src/data/dm.rs)` 目前只删用户记录并移除内存 manager；`[Db::delete_user()](../src/data/db/driver/base.rs)` 也只调用 `user_db.delete()`，不会清理该用户 memo 目录                             | 会留下孤儿文件，逻辑数据和物理存储状态不一致                         |
| API 契约比较粗糙   | `[PATCH /me/{nickname}](../src/routers/me.rs)` 用路径参数更新昵称；`[PUT /tag/{old_tag}](../src/routers/tag.rs)` 用 JSON 字符串承载新标签并要求用 `                                                                     | `代替`/`；`[main.rs](../src/main.rs)` 里监听地址和端口仍写死 |
| 抽象层数偏深但边界仍模糊 | 现在同时存在 `UserDb / MemoDb / Db / DataManager / AppState` 多层抽象，但实际只有 `MdDb` 一个落地实现，路由层仍然直接感知很多底层操作形状                                                                                                | 一旦重构，很容易跨多层一起改；“抽象存在”不等于“边界已经清晰”               |
| 回归保护仍偏单元级    | 现有 `120` 个测试主要集中在 model、文件存储和少量 handler 级函数；缺少真实 HTTP 层、cookie refresh、删除用户清理存储等关键流程回归                                                                                                           | 不适合在没有额外保护网的情况下大幅调整服务边界和 API 细节                |


## 4. 下一步重构的主要任务

1. 先重新切清“路由层 / 服务层 / 存储层”的职责边界，避免继续把所有流程堆到 `[DataManager](../src/data/dm.rs)` 和 `[AppState](../src/routers/state.rs)` 上。
2. 拆掉单个全局锁带来的串行化路径，至少要把“读操作”和“写操作”从今天这种统一持锁形态里分出来，并评估是否需要按用户粒度管理状态。
3. 收窄热点路径的全量重算成本，优先处理统计重建、标签重命名回写和“先全量命中、再分页”的搜索流程。
4. 修正文件存储生命周期，补齐删除用户时的目录清理、失败回滚边界和持久化一致性规则，避免继续出现逻辑删除和物理残留脱节。
5. 统一 HTTP 契约和运行配置，把昵称更新、标签重命名这类接口改成更稳定的 request / response DTO，并把监听地址、端口等运行参数从写死值中抽出来。
6. 补齐关键链路回归，优先覆盖“注册 / 登录 / refresh / memo CRUD / search / rename tag / delete user”这条真实服务工作流。
7. 把 `docs/` 目录确立为后续重构文档的主入口，并逐步废弃那些已经漂移的 `src/**/README*.md` 说明，减少“代码是真的、文档是旧的”这种认知负担。

## 5. 暂时不应重新打开的议题

- 不要立刻把文件存储切到 SQLite / Postgres；当前更优先的是先把服务边界和热点路径整理清楚，否则只是把复杂度搬家
- 不要先重写 JWT + refresh cookie 认证方案；当前认证表面已经够用，内部重构阶段更应该保持对前端的契约稳定
- 不要把问题升级成“拆服务 / 上微服务”；当前主要矛盾仍然在单体内部结构，而不是部署形态

## 6. 文档导航

- [pre-refactor-summary.md](./pre-refactor-summary.md)：总览与结论
- [架构现状.md](./架构现状.md)：目录、请求链路、状态模型、并发边界和存储读写路径
- [重构路线图.md](./重构路线图.md)：阶段划分、优先级、完成标准和回归要求
- 后端服务器当前不需要单独的 `UI规范.md`
