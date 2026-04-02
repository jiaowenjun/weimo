# weimo-mac

`weimo-mac` 是 Weimo 的 macOS 原生客户端，当前基于 `SwiftUI + Observation + URLSession` 构建，负责桌面端的登录、工作台、设置与 memo 编辑体验。

## 当前能力

- 会话恢复、登录、注册并自动进入工作台
- 默认连接 `http://127.0.0.1:8000`
- 侧栏显示当前用户、统计概览、快捷日期筛选与标签树
- 标签筛选、标签重命名、全文搜索与日期过滤
- memo 新建、编辑、删除与分页阅读
- 设置页支持主题、是否带入当前选中标签、是否显示统计面板
- Keychain token store、mock auth 和 UI 测试隔离配置

## 打开与运行

- 用 Xcode 打开 `weimo-mac/weimo.xcodeproj`
- 选择 `weimo` scheme
- 运行 macOS target

默认 API 基础地址由 `AppConfiguration` 解析，优先级如下：

1. 环境变量 `WEIMO_API_BASE_URL`
2. App Info Dictionary 中的 `WEIMO_API_BASE_URL`
3. 默认值 `http://127.0.0.1:8000`

## 常用配置

| 配置 | 用途 |
| --- | --- |
| `WEIMO_API_BASE_URL` | 覆盖默认服务端地址 |
| `WEIMO_UI_TEST_MOCK_AUTH=1` | 启用 UI 测试 mock auth |
| `-WeimoUITestMockAuth` | 通过启动参数启用 mock auth |
| `WEIMO_AUTH_USER_DEFAULTS_SUITE` | 隔离 token store / UI 测试命名空间 |

## 测试

```bash
xcodebuild -project weimo-mac/weimo.xcodeproj \
  -scheme weimo \
  -destination 'platform=macOS,arch=arm64' \
  test -only-testing:weimoTests
```

完整工程与 UI 测试基线说明见 [`docs/README.md`](./docs/README.md) 和 [`docs/重构路线图.md`](./docs/重构路线图.md)。

## 主要目录

```text
weimo-mac/
├── docs/
├── weimo/          # App / Features / Shared
├── weimoTests/
└── weimoUITests/
```

其中：

- `weimo/App` 负责配置读取、组合装配与根视图
- `weimo/Features/Auth` 负责登录 / 注册 / 会话恢复
- `weimo/Features/Workspace` 负责侧栏、筛选、列表、编辑器与设置
- `weimo/Shared` 负责网络层、模型、偏好与共用 UI

## 文档导航

- 项目专题索引：[`docs/README.md`](./docs/README.md)
- 文档规范：[`../docs/项目文档规范.md`](../docs/项目文档规范.md)
- 架构现状：[`docs/架构现状.md`](./docs/架构现状.md)
- UI 规范：[`docs/UI规范.md`](./docs/UI规范.md)
- 重构路线图：[`docs/重构路线图.md`](./docs/重构路线图.md)
- 仓库总览：[`../README.md`](../README.md)
- 关联项目：
  [`../weimo-server/README.md`](../weimo-server/README.md)、
  [`../weimo-react/README.md`](../weimo-react/README.md)、
  [`../weimo-cli/README.md`](../weimo-cli/README.md)
