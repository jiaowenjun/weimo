# weimo-mac 命令行 UI 测试排障参考

## 背景

这份参考总结了 `weimo-mac` 通过命令行执行 macOS UI 测试时遇到的真实问题、排查过程和当前可行建议，用来帮助后续快速判断问题是在测试基础设施层，还是在业务测试逻辑层。

## 核心判断

- 真正的阻塞点通常不是断言失败，而是 `WeimoMacUITests-Runner.app` 在建立测试连接前就被系统杀掉。
- 在 `CODE_SIGNING_ALLOWED=NO` 条件下，这个问题会稳定复现。
- 更换全新的 `DerivedData` 目录可以清掉构建产物权限残留，但只要 runner 仍被系统判定为不可信，问题依旧会出现。

## 典型症状

当终端里出现下面这类错误时，优先判断为基础设施问题，而不是业务代码问题：

```text
WeimoMacUITests-Runner (...) encountered an error
Early unexpected exit, operation never finished bootstrapping
Test crashed with signal kill before establishing connection.
```

这些信号说明 UI runner 根本没有进入测试用例执行阶段。

## 根因证据

系统日志会直接给出拒绝原因：

```text
AppleSystemPolicy: Security policy would not allow process: ..., WeimoMacUITests-Runner
```

签名校验也会暴露 runner 不受信任：

```bash
codesign --verify --deep --strict --verbose=2 /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app
```

典型输出：

```text
CSSMERR_TP_NOT_TRUSTED
```

一旦看到这两个信号，就应优先把问题归到“runner 签名或信任链不满足系统要求”，而不是继续修改业务交互逻辑。

## 推荐排查流程

### 1. 先确认是否是测试基础设施问题

如果直接在沙箱里执行测试，可能先遇到 XCTest 基础设施访问限制：

```text
com.apple.testmanagerd.control ... Sandbox restriction
```

优先在沙箱外重新执行测试命令：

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

runner 在启动前退出时，不要只看终端最后几行，先导出完整诊断：

```bash
/Applications/Xcode.app/Contents/Developer/usr/bin/xcresulttool export diagnostics \
  --path /tmp/weimo-mac-ui-derived/Logs/Test/Test-WeimoMac-YYYY.MM.DD_HH-MM-SS-+0800.xcresult \
  --output-path /tmp/weimo-ui-diag
```

导出后重点检查：

- `Session-WeimoMacUITests-*.log`
- `testmanagerd.log`
- `test-session-systemlogs-*.logarchive`

### 3. 读取系统日志归档

定位 runner 是否被系统安全策略拦截时，最有效的是直接读导出的 `logarchive`：

```bash
/usr/bin/log show \
  --archive '/tmp/weimo-ui-diag/0_Test_My Mac_Diagnostics/My Mac_00008103-001009EC0E62001E/test-session-systemlogs-*.logarchive' \
  --style compact \
  --predicate 'process == "WeimoMacUITests-Runner" OR eventMessage CONTAINS[c] "Security policy would not allow process"' \
  --last 2m
```

如果日志里同时出现如下信息，就可以确认不是测试代码本身的问题：

```text
Successfully spawned WeimoMacUITests-Runner
AppleSystemPolicy: Security policy would not allow process
```

### 4. 检查签名状态

顺手检查 runner 和测试 bundle 的签名状态：

```bash
codesign -dv /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app
codesign -dv /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app/Contents/PlugIns/WeimoMacUITests.xctest
codesign --verify --deep --strict --verbose=2 /tmp/weimo-mac-ui-derived/Build/Products/Debug/WeimoMacUITests-Runner.app
```

如果 `verify` 阶段返回 `CSSMERR_TP_NOT_TRUSTED`，说明系统并不信任当前 runner。

## DerivedData 相关经验

混用不同签名方式并反复复用同一个 `DerivedData` 目录时，可能出现这类额外噪声：

```text
CreateUniversalBinary ... Operation not permitted
```

这类问题容易和真正的 runner 启动问题混在一起，导致判断失真。最简单的处理方式通常不是继续局部清理，而是直接切到全新的 `DerivedData` 路径，例如：

```bash
-derivedDataPath /tmp/weimo-mac-ui-derived
```

但要明确说明：新建 `DerivedData` 只能解决构建产物权限残留，不能解决 runner 被系统安全策略拦截的问题。

## 当前结论

- `CODE_SIGNING_ALLOWED=NO` 不适合作为 macOS UI 测试的长期运行方式。
- 新建 `DerivedData` 可以解决权限残留问题，但不能解决 runner 不受信任的问题。
- 如果必须从命令行稳定执行 UI 测试，重点应放在让 `WeimoMacUITests-Runner.app` 获得受信任签名。

## 后续建议

- 继续用现有命令行方案执行单元测试。
- 优先在能提供受信任签名的环境里执行 UI 测试。
- 如果再次遇到“未进入任何测试用例就提前退出”，先走这份流程，不要优先怀疑业务交互逻辑。
