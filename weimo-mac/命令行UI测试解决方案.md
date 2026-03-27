# weimo-mac 命令行 UI 测试解决方案

## 背景

这份文档记录了在 `weimo-mac` 中通过命令行执行 macOS UI 测试时遇到的实际问题、排查过程和当前可行建议，供后续排障参考。

## 这次遇到的核心问题

- UI 测试真正的阻塞点不是断言失败，而是 `WeimoMacUITests-Runner.app` 在建立测试连接前就被系统杀掉。
- 在 `CODE_SIGNING_ALLOWED=NO` 条件下，这个问题稳定复现。
- 即使换了全新的 `DerivedData` 目录，只要 runner 仍然被系统判定为不可信，问题依旧会出现。

## 典型症状

- `xcodebuild test` 最终报错：

```text
WeimoMacUITests-Runner (...) encountered an error
Early unexpected exit, operation never finished bootstrapping
Test crashed with signal kill before establishing connection.
```

- 这类失败说明 UI runner 根本没有进入测试用例执行阶段，所以不要先去怀疑业务断言或交互代码。

## 根因结论

- 系统日志里能看到明确原因：

```text
AppleSystemPolicy: Security policy would not allow process: ..., WeimoMacUITests-Runner
```

- 对 runner 做签名校验时也能看到不可信状态：

```bash
codesign --verify --deep --strict --verbose=2 /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app
```

- 典型输出：

```text
CSSMERR_TP_NOT_TRUSTED
```

- 这说明后续如果还要在命令行里跑 macOS UI 测试，优先方向应该是“让 UI runner 使用受信任签名”，而不是继续修改业务代码。

## 推荐排查流程

### 1. 先确认是不是测试基础设施问题

如果在沙箱里直接跑测试，可能先遇到 XCTest 基础设施限制：

```text
com.apple.testmanagerd.control ... Sandbox restriction
```

建议先在沙箱外执行测试命令。

示例：

```bash
/Applications/Xcode.app/Contents/Developer/usr/bin/xcodebuild \
  -project /Users/jwj/workspace/weimo/weimo-mac/WeimoMac.xcodeproj \
  -scheme WeimoMac \
  -sdk macosx \
  -derivedDataPath /tmp/weimo-mac-ui-derived \
  test \
  -only-testing:WeimoMacUITests
```

### 2. 导出 xcresult 诊断包

当 runner 在启动前就退出时，先不要只看终端最后几行，应该把诊断导出来：

```bash
/Applications/Xcode.app/Contents/Developer/usr/bin/xcresulttool export diagnostics \
  --path /tmp/weimo-mac-ui-derived/Logs/Test/Test-WeimoMac-YYYY.MM.DD_HH-MM-SS-+0800.xcresult \
  --output-path /tmp/weimo-ui-diag
```

导出后重点关注：

- `Session-WeimoMacUITests-*.log`
- `testmanagerd.log`
- `test-session-systemlogs-*.logarchive`

### 3. 读取系统日志归档

定位 runner 是否被系统安全策略拦截时，最有效的是直接看导出的 `logarchive`：

```bash
/usr/bin/log show \
  --archive '/tmp/weimo-ui-diag/0_Test_My Mac_Diagnostics/My Mac_00008103-001009EC0E62001E/test-session-systemlogs-*.logarchive' \
  --style compact \
  --predicate 'process == "WeimoMacUITests-Runner" OR eventMessage CONTAINS[c] "Security policy would not allow process"' \
  --last 2m
```

如果日志里出现下面这类内容，就可以确认不是测试代码本身的问题：

```text
Successfully spawned WeimoMacUITests-Runner
AppleSystemPolicy: Security policy would not allow process
```

### 4. 检查签名状态

除了日志，最好顺手检查一下 runner 和测试产物的签名状态：

```bash
codesign -dv /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app
codesign -dv /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app/Contents/PlugIns/WeimoMacUITests.xctest
codesign --verify --deep --strict --verbose=2 /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app
```

如果 `verify` 阶段返回 `CSSMERR_TP_NOT_TRUSTED`，说明系统并不信任当前 runner。

## DerivedData 相关经验

- 混用不同签名方式并反复复用同一个 `DerivedData` 目录时，出现过下面这种派生问题：

```text
CreateUniversalBinary ... Operation not permitted
```

- 这类问题容易和真正的 UI runner 问题混在一起，导致判断失真。
- 遇到这种情况，最简单的处理方式不是继续清理局部文件，而是直接换一个全新的 `DerivedData` 路径。

推荐做法：

```bash
-derivedDataPath /tmp/weimo-mac-ui-derived
```

## 当前结论

- `CODE_SIGNING_ALLOWED=NO` 不适合作为 macOS UI 测试的长期运行方式。
- 新建 `DerivedData` 可以解决构建产物权限残留问题，但不能解决 runner 被系统安全策略拦截的问题。
- 如果后续一定要从命令行稳定执行 UI 测试，重点应放在让 `WeimoMacUITests-Runner.app` 获得受信任签名。

## 后续建议

- 单元测试可以继续使用当前命令行方案执行。
- UI 测试优先考虑在能提供受信任签名的环境中运行。
- 如果再次遇到“未进入任何测试用例就提前退出”，先走本文的诊断流程，不要优先怀疑业务交互逻辑。
