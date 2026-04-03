# AppState 说明

`state.rs` 定义了路由层统一使用的 `AppState<U, M>`。

## 当前结构

`AppState` 当前持有两部分：

- `dm: DataManager<U, M>`
- `config: Arc<ServerConfig>`

## 当前职责

- 对路由层暴露用户、memo、tag、stats 的统一访问方法
- 透传运行配置给 CORS、Cookie 等外围逻辑
- 隐藏 `DataManager` 的内部组织方式

## 重要说明

- 当前 `AppState` 本身不再额外包一层全局 `Mutex`
- 并发控制位于 `DataManager` 内部：
  - 共享 `Db` 使用 `RwLock`
  - 每个用户的 `MemoManager` 也使用独立 `RwLock`

## 继续阅读

- 路由总览：[`README.md`](./README.md)
- 数据层总览：[`../data/README.md`](../data/README.md)
