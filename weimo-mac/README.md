# weimo-mac

`weimo-mac` 是 `weimo-react` 的 macOS 26+ 原生 SwiftUI 重写版，定位为桌面主工作台客户端。

## 当前能力

- 登录
- 主工作台双栏布局
- 搜索、标签树、日期筛选
- 统计热力图
- 笔记新建、编辑、删除
- 原生 `TextEditor + Markdown 预览` 编辑器
- Keychain 持久化 access token
- `401 -> /auth/refresh -> 重放请求`
- 应用内设置服务端地址与外观

## 打开方式

1. 用 Xcode 打开 [WeimoMac.xcodeproj](./WeimoMac.xcodeproj)
2. 选择 `WeimoMac` scheme
3. 运行 macOS App

## 服务端地址

- 默认值：`http://127.0.0.1:8000/api`
- 客户端会兼容直接填 `http://127.0.0.1:8000`
- 可在应用设置里修改

## 测试与验证

- 仓库内包含单元测试与 UI 测试 target
- 当前环境下 `xcodebuild` 因本机 Xcode 插件状态异常无法直接运行
- 已使用 `swiftc` 在 `MacOSX26.4.sdk` 上完成应用源码与测试源码的 typecheck
