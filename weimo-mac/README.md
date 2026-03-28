# weimo-mac

`weimo-mac` 是 `weimo` 的 macOS 26 原生 SwiftUI 前端壳层。

当前版本只实现 UI，不包含登录、网络请求、数据模型、编辑器或设置功能。

## 当前界面

- 主窗口使用 `NavigationSplitView`
- 侧边栏顶部显示用户名 `user`
- 主区域显示标题 `weimo`
- 使用 macOS 26 SwiftUI 和 Liquid Glass 原生视觉

## 打开方式

1. 用 Xcode 打开 [WeimoMac.xcodeproj](./WeimoMac.xcodeproj)
2. 选择 `WeimoMac` scheme
3. 运行 macOS App

## 验证

```bash
xcodebuild -project weimo-mac/WeimoMac.xcodeproj -scheme WeimoMac build
```

如果命令行 UI 测试在 runner 启动前退出，请参考仓库技能：

- `/Users/wenjun/workspace/weimo/.codex/skills/weimo-mac-ui-test-diagnostics/SKILL.md`
