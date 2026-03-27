# SwiftUI Skills Summary

## 1. 总览

这 5 个 skill 都围绕 SwiftUI 开发，但关注层次并不相同：

- `swiftui-pro` 是广谱审查型 skill，覆盖 API、视图结构、数据流、导航、设计、无障碍、性能、Swift 语言和代码卫生。
- `swiftui-liquid-glass` 是面向 iOS 26+ Liquid Glass 的专题 skill，聚焦玻璃材质 API 的正确使用、视觉一致性和降级策略。
- `swiftui-performance-audit` 是性能诊断型 skill，重点处理卡顿、掉帧、CPU/内存异常、布局抖动和无效重绘。
- `swiftui-ui-patterns` 是构建指南型 skill，强调如何从零开始或在现有项目中采用现代 SwiftUI 模式搭建界面、导航、状态和异步交互。
- `swiftui-view-refactor` 是结构重构型 skill，专注把臃肿、混杂逻辑的 SwiftUI 视图整理成更小、更稳定、更易维护的视图树。

可以把它们理解为五种不同角色：

| Skill | 主要角色 | 核心问题 |
| --- | --- | --- |
| `swiftui-pro` | 全面 reviewer | 这段 SwiftUI 代码整体是不是现代、正确、可维护、可访问、性能稳健？ |
| `swiftui-liquid-glass` | 专题 reviewer / implementer | 这块 UI 是否应该使用 Liquid Glass？用法是否符合 iOS 26+ 原生规范？ |
| `swiftui-performance-audit` | 性能诊断顾问 | 为什么会卡、耗电、掉帧、内存涨、重绘过多？ |
| `swiftui-ui-patterns` | 构建手册 | 这个界面、导航和状态应该按什么 SwiftUI 模式来搭？ |
| `swiftui-view-refactor` | 重构教练 | 这个 view 太大太乱了，怎样拆分和整理才更稳定、清晰？ |

## 2. 各 Skill 主要内容

### 2.1 `swiftui-pro`

**定位**

面向 SwiftUI 项目的综合审查 skill，覆盖面最广，适合做通用代码 review 或健康检查。

**主要内容**

- 按顺序检查现代 API、视图与 modifier、动画写法。
- 审查数据流和状态管理是否正确。
- 审查导航实现是否现代、性能是否合理。
- 检查设计是否符合 Apple HIG 和可访问性要求。
- 检查性能、Swift 代码质量和代码卫生。
- 默认基线偏现代：iOS 26、Swift 6.2、现代并发、尽量不用 UIKit、不随意引入第三方框架。

**输出特征**

- 明确要求按文件组织问题。
- 每个问题给出规则名、行号、before/after 修复示例。
- 最后给优先级总结。

**适用场景**

- 对一个 SwiftUI PR 做全面 review。
- 想检查项目是否还在使用旧 API 或反模式。
- 想一次性评估架构、无障碍、性能、设计一致性。

**不太适合单独使用的场景**

- 只想解决某个非常明确的性能瓶颈时，它不如 `swiftui-performance-audit` 聚焦。
- 只做 Liquid Glass 设计落地时，它不如 `swiftui-liquid-glass` 专门。

### 2.2 `swiftui-liquid-glass`

**定位**

面向 iOS 26+ Liquid Glass API 的专项 skill，重点是原生玻璃效果的实现、审查和演进。

**主要内容**

- 按“审查现有功能 / 改造现有功能 / 新实现功能”三条路径展开。
- 强调使用原生 API，如 `glassEffect`、`GlassEffectContainer`、玻璃按钮样式。
- 强调 modifier 顺序、shape 一致性、容器分组、interactive 只用于可交互元素。
- 强调 `#available(iOS 26, *)` 和非玻璃降级方案。
- 对多元素玻璃布局、玻璃过渡和 morphing 提供明确建议。

**输出特征**

- 偏实施与设计校验。
- 更像一份专题实施 checklist 和 review checklist。

**适用场景**

- 现有界面要升级为 Liquid Glass 风格。
- 新功能要采用 iOS 26 的玻璃视觉语言。
- 需要检查某个玻璃界面是否用了错误的容器、顺序或交互方式。

**不太适合单独使用的场景**

- 普通 SwiftUI 结构重构、导航设计、状态所有权分析，不是它的核心。
- 排查滚动卡顿或内存压力时，不是首选。

### 2.3 `swiftui-performance-audit`

**定位**

专门用于 SwiftUI 运行时性能问题排查，强调“先代码，后 profiling”。

**主要内容**

- 先对症状分类：慢渲染、滚动卡顿、CPU 高、内存增长、hang、过度刷新。
- 先做代码级审查，重点看 observation fan-out、列表 identity、`body` 内重计算、布局抖动、图片主线程开销、动画范围过大。
- 如果代码无法解释问题，再引导收集 Instruments、SwiftUI timeline、Time Profiler 等运行证据。
- 输出时区分“代码怀疑”与“trace 证据”。
- 修复建议强调有针对性：缩小状态作用域、稳定 identity、把重计算搬出 `body`、降低布局复杂度、图像预处理。

**输出特征**

- 偏诊断报告。
- 需要给出指标、问题优先级、修复建议、验证步骤。

**适用场景**

- 某个列表掉帧、某个页面滚动不顺。
- 某个 SwiftUI feature 电量消耗异常、CPU 持续高。
- 需要从代码和运行证据结合定位性能问题。

**不太适合单独使用的场景**

- 单纯做 UI 架构设计或视图拆分时，它过于聚焦性能。

### 2.4 `swiftui-ui-patterns`

**定位**

面向“如何正确构建 SwiftUI 界面”的模式手册，覆盖项目搭建、状态所有权、导航、sheet、异步加载和预览。

**主要内容**

- 区分“现有项目接入”和“新项目脚手架”两种起点。
- 强调 modern SwiftUI state：`@State`、`@Binding`、`@Observable`、`@Environment`。
- 给出明确的 state ownership 对照表，帮助决定该用哪种 property wrapper。
- 强调组合优先、小视图、环境注入与显式依赖注入的平衡。
- 对 `TabView`、`NavigationStack`、sheet、deeplink、async state、preview、performance guardrail 给出索引式指导。
- 明确列出常见 anti-pattern：巨型 view、多个布尔值控制互斥弹窗、在 `body` 路径里发起服务调用、滥用 `AnyView`、滥用 `@EnvironmentObject`。

**输出特征**

- 偏“怎么搭”和“该遵循什么模式”。
- 更像开发过程中的实施手册，而不是事后审查报告。

**适用场景**

- 从零搭一个 SwiftUI feature 或新 app shell。
- 想设计 Tab、导航、sheet、异步加载和预览结构。
- 团队要统一状态所有权和依赖注入模式。

**不太适合单独使用的场景**

- 已知某个 view 特别臃肿，需要精确重构动作时，不如 `swiftui-view-refactor` 直接。
- 遇到具体性能异常时，不如 `swiftui-performance-audit` 专注。

### 2.5 `swiftui-view-refactor`

**定位**

专门面向 SwiftUI 视图文件的结构整理和重构，目标是让视图更小、更稳定、更显式。

**主要内容**

- 明确规定 view 文件从上到下的组织顺序。
- 强调 MV 优先而不是默认 MVVM。
- 强调把长 `body` 拆成专门的子视图类型，而不是堆很多 `private var section: some View`。
- 强调把 action 和 side effect 从 `body` 抽离出去。
- 强调保持稳定 view tree，避免顶层 `if/else` 交换不同根视图。
- 对已有 view model 的处理给出清晰约束：非必要不引入，新建时应非 optional，并在 `init` 中初始化。
- 强调 Observation 的正确用法，以及大文件超过约 300 行时要积极拆分。

**输出特征**

- 偏“结构性重构指南”。
- 重点不是设计新交互，而是整理已有代码组织和依赖结构。

**适用场景**

- 一个 SwiftUI 页面越来越长，逻辑和布局混在一起。
- 需要拆分子视图、提炼 action、规范 state 和依赖注入。
- 想把历史 MVVM 文件逐步拉回更轻量的 SwiftUI 风格。

**不太适合单独使用的场景**

- 从零设计复杂导航体系时，`swiftui-ui-patterns` 更全面。
- 专门排查掉帧卡顿时，`swiftui-performance-audit` 更直击问题。

## 3. 相同点

这 5 个 skill 虽然侧重点不同，但共享一套明显一致的 SwiftUI 方法论：

- **都偏现代 SwiftUI。** 都鼓励使用最新、原生、声明式的 SwiftUI 模式，而不是回退到 UIKit 或过时写法。
- **都强调状态与数据流要清晰。** 不论是 `swiftui-pro`、`swiftui-ui-patterns` 还是 `swiftui-view-refactor`，都在强调 ownership、observation scope 和依赖注入的清晰边界。
- **都强调小而稳定的视图组织。** `swiftui-ui-patterns` 和 `swiftui-view-refactor` 最明显，`swiftui-pro` 和 `swiftui-performance-audit` 也会把“大而混乱的视图结构”视为问题来源。
- **都关注性能，只是深度不同。** `swiftui-performance-audit` 最专门，`swiftui-pro` 和 `swiftui-ui-patterns` 也都把性能作为重要维度，`swiftui-liquid-glass` 甚至提醒玻璃效果也要有性能意识。
- **都鼓励显式约束和可验证性。** 几乎每个 skill 都包含 checklist、workflow 或验证步骤，说明它们不是泛泛建议，而是可执行的开发规范。
- **都尽量避免不必要的复杂层。** 比如避免滥用 view model、避免多布尔状态、避免顶层条件分支切根视图、避免过度包装。

## 4. 主要差异

### 4.1 按目标不同

| Skill | 主要目标 |
| --- | --- |
| `swiftui-pro` | 全面审查代码质量和现代性 |
| `swiftui-liquid-glass` | 正确采用和审查 Liquid Glass 视觉体系 |
| `swiftui-performance-audit` | 定位并修复性能问题 |
| `swiftui-ui-patterns` | 提供构建界面和状态结构的模式指导 |
| `swiftui-view-refactor` | 重构视图文件结构和职责边界 |

### 4.2 按工作方式不同

- `swiftui-pro` 偏完整 review 流程，从 API 到 hygiene 一路检查。
- `swiftui-liquid-glass` 偏专题设计/实现路径，围绕具体视觉 API 做专项判断。
- `swiftui-performance-audit` 是诊断式工作流，先分类症状，再看代码，再决定是否需要 profiling。
- `swiftui-ui-patterns` 偏“实施前/实施中”的构建指导。
- `swiftui-view-refactor` 偏“已有代码整理”的结构重构流程。

### 4.3 按输出物不同

- `swiftui-pro` 期待输出按文件列举的问题与修复示例。
- `swiftui-performance-audit` 期待输出指标、优先级、证据与 remediation。
- `swiftui-ui-patterns` 更像一套模式索引和实施步骤。
- `swiftui-view-refactor` 更像重构规则集和改造顺序。
- `swiftui-liquid-glass` 更像专题 checklist 与 implementation guidance。

### 4.4 按覆盖范围不同

- `swiftui-pro` 覆盖范围最广，但每个维度不会像专项 skill 那样深入。
- `swiftui-performance-audit` 和 `swiftui-liquid-glass` 都是窄而深。
- `swiftui-ui-patterns` 与 `swiftui-view-refactor` 介于两者之间，前者更偏“设计模式”，后者更偏“代码重整”。

### 4.5 按时机不同

| 阶段 | 更适合的 Skill |
| --- | --- |
| 需求实现前做技术路线设计 | `swiftui-ui-patterns` |
| 新功能采用 Liquid Glass | `swiftui-liquid-glass` |
| 已有页面代码越写越乱 | `swiftui-view-refactor` |
| 出现卡顿、掉帧、CPU/内存问题 | `swiftui-performance-audit` |
| 提交前做综合质量审查 | `swiftui-pro` |

## 5. 场景选型建议

### 5.1 如果你的目标是“全面检查”

优先选 `swiftui-pro`。

它最像总检工具，适合在 PR review、重构验收、迁移现代 API、做整体健康检查时使用。

### 5.2 如果你的目标是“把界面搭对”

优先选 `swiftui-ui-patterns`。

它最适合回答这些问题：

- 这个状态该放哪？
- 该用 `@State` 还是 `@Binding` 还是 `@Environment`？
- Tab、导航、sheet、deeplink 该怎么布置？
- 异步加载和 preview 应该怎样组织？

### 5.3 如果你的目标是“把旧 view 拆干净”

优先选 `swiftui-view-refactor`。

它最适合回答这些问题：

- 这个 500 行 view 怎么拆？
- action 和 side effect 应该放哪？
- 什么时候该抽子视图，什么时候不该堆 computed `some View`？
- 如何避免顶层条件导致 view tree 不稳定？

### 5.4 如果你的目标是“让界面用上 iOS 26 玻璃效果”

优先选 `swiftui-liquid-glass`。

它特别适合以下情况：

- 需要把卡片、按钮、chip、工具条做成玻璃质感。
- 想判断哪些元素应该玻璃化，哪些不应该。
- 需要处理 `GlassEffectContainer`、`interactive()`、fallback、morphing transition。

### 5.5 如果你的目标是“查性能问题”

优先选 `swiftui-performance-audit`。

它适合的不是泛泛“优化一下”，而是更具体的运行问题：

- 列表滚动掉帧。
- 某个界面频繁重绘。
- CPU、电量、内存异常。
- 布局链复杂导致渲染代价高。

## 6. 推荐组合使用方式

很多真实任务并不是单一 skill 能覆盖，下面这些组合尤其常见：

### `swiftui-ui-patterns` + `swiftui-view-refactor`

适合“边设计边清理”：

- 前者决定正确的状态、导航和依赖组织方式。
- 后者负责把已有 view 文件真正拆成清晰结构。

### `swiftui-pro` + `swiftui-performance-audit`

适合“先全面 review，再深挖性能”：

- `swiftui-pro` 先扫出通用问题。
- `swiftui-performance-audit` 再聚焦性能热点和证据链。

### `swiftui-liquid-glass` + `swiftui-pro`

适合“引入新视觉语言，但不牺牲整体质量”：

- `swiftui-liquid-glass` 保证专题 API 用对。
- `swiftui-pro` 补上无障碍、通用 API 现代性、代码卫生等外围质量检查。

### `swiftui-ui-patterns` + `swiftui-liquid-glass`

适合“做一个全新的现代 iOS 26 风格界面”：

- `swiftui-ui-patterns` 决定整体结构和交互模型。
- `swiftui-liquid-glass` 决定玻璃视觉层的落地方式。

## 7. 一句话结论

如果只记一句话，可以这样区分：

- `swiftui-pro`：全面审查。
- `swiftui-liquid-glass`：玻璃专题。
- `swiftui-performance-audit`：性能诊断。
- `swiftui-ui-patterns`：构建模式。
- `swiftui-view-refactor`：结构重构。

在实际项目里，最常见的顺序往往是：

1. 用 `swiftui-ui-patterns` 设计结构。
2. 用 `swiftui-view-refactor` 整理实现。
3. 用 `swiftui-liquid-glass` 加专题视觉。
4. 用 `swiftui-performance-audit` 修性能热点。
5. 最后用 `swiftui-pro` 做整体收口审查。
