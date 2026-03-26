# Command Dock 与底栏规范

本文档沿用旧文件名，继续承接原“状态栏规范”的职责，但当前约束对象已经变为 `Workspace + Command Dock` 模型。

适用范围：

- `weimo-cli/src/ui/components/command_dock.rs`
- `weimo-cli/src/ui/mod.rs`
- `weimo-cli/src/config.rs` 中与 `ui.command_dock`、`ui.workspace`、`ui.editor` 相关的配置
- 底栏提示、命令栏高度、层级与显隐相关测试

## 修改流程

以后凡是修改底栏提示、命令栏布局、层级关系、快捷键提示文案，必须遵循以下顺序：

1. 先修订本文档，明确展示规则和交互优先级。
2. 再修改实现代码与测试。
3. 保证代码行为、README、帮助浮层与本文档一致。

## 目标

`Command Dock` 同时承担两层职责：

- 折叠态：提供当前上下文提示与最重要快捷键提醒
- 展开态：提供命令输入、候选列表与命令执行入口

它不承担以下职责：

- 不展示瞬时业务状态文本
- 不替代帮助浮层
- 不显示冗余元数据，例如当前标签路径、笔记序号、预览滚动位置

## 渲染层级

`Workspace` 固定按以下顺序渲染：

1. `Workspace Base`：`Sidebar + Memo List + collapsed Command Dock`
2. `Preview`：`Docked` 或 `Fullscreen`
3. `Editor`：`Overlay` 或 `Fullscreen`
4. `Expanded Command Dock`

额外规则：

- `Help` / `Confirm` / `TagPicker` 属于 modal，出现时必须先关闭 expanded dock
- modal 覆盖第 1-3 层，但不改变被覆盖层的内部状态
- `Editor` 高于 `Preview`
- expanded dock 高于 editor 与 preview

## 折叠态规则

### 布局

- 固定在底部，占用 `ui.command_dock.collapsed_height`
- v1 默认高度为 1 行
- 内容必须单行展示，不允许换行

### 文案

- 只展示当前上下文和 1 到 3 个最关键动作
- 文案格式统一为 `按键 动作`
- 动作描述必须短、稳定、可扫描
- 应优先提示：
  - `Ctrl+H 帮助`
  - `Ctrl+P 命令栏`
  - 当前上下文最直接的关闭 / 返回 / 主操作

### 禁止项

- 不展示业务状态文本
- 不展示长句说明
- 不重复帮助浮层已完整列出的说明

### Memo Search 提示

- `Memo List` 普通态下，折叠提示应包含 `/ 搜索`
- `Memo List` 搜索输入态下，折叠提示应优先展示 `Enter 应用搜索`、`Backspace 删除`、`Esc 取消`
- `Memo List` 已应用搜索时，折叠提示应优先展示 `/ 重新搜索`、`Esc 清除搜索`

## 展开态规则

### 布局

- 默认高度 `ui.command_dock.expanded_height`
- 紧凑宽度下使用 `ui.command_dock.compact_expanded_height`
- 顶部为输入行，底部为候选列表
- 候选列表必须显示命令名称，并尽量保留分类与快捷键提示

### 交互

- `Ctrl+P`：聚焦 / 展开 / 收起
- 输入字符：筛选命令
- `↑ / ↓`：切换候选
- `Enter`：执行命令
- `Esc`：收起 expanded dock

### 关闭规则

- 打开 `Help` / `Confirm` / `TagPicker` 时，expanded dock 必须先关闭
- 执行命令后，expanded dock 默认关闭

## 宽度与布局约束

工作区宽度分档：

- `width >= 120`：允许 `Preview Docked`
- `90 <= width < 120`：保留侧栏，预览改为 `Overlay`
- `width < 90`：自动隐藏侧栏，标签改走 `TagPicker`

编辑器约束：

- 宽屏默认使用 `Editor Overlay`
- `Editor Overlay` 尺寸由 `ui.editor.overlay_width_ratio` 与 `ui.editor.overlay_height_ratio` 控制
- 宽度不足时直接进入 `Editor Fullscreen`

## 工作区与命令栏联动规则

- `Tab / Shift+Tab` 只遍历当前可见 pane
- `t` 在侧栏可见时聚焦标签树；侧栏不可见时打开 `TagPicker`
- `Memo List` 按 `/` 进入笔记搜索输入态
- 搜索输入态吞掉工作区单键操作；`r`、`n`、`e`、`d`、分页和打开预览都不应生效
- 搜索结果直接复用当前 `Memo List`，不创建新的 pane 或 overlay
- `Enter / Space` 从列表打开预览
- 从列表或预览进入编辑器时，若之前预览可见，需暂时隐藏并在退出编辑器后恢复
- `Preview Fullscreen` 在使用 `h / l` 切换笔记时必须保持全屏态

## Esc 优先级

`Esc` 的回退顺序固定为：

1. `Confirm / Help / TagPicker`
2. expanded `Command Dock`
3. `Preview Fullscreen`
4. `Editor`
5. `Preview Docked`
6. 返回 `Memo List`

Memo List 额外规则：

- 搜索输入态下，`Esc` 只取消当前输入，不清除已应用结果
- 已应用搜索且当前不在输入态时，`Esc` 先清除搜索，再恢复普通列表

编辑器内额外规则：

- 非 Normal 模式下，`Esc` 先回到 Normal
- Normal 模式下，`Esc` 关闭编辑器
- 存在脏数据时，先弹出确认框

## 文案稳定性要求

以下词汇属于稳定文案：

- `命令栏`
- `帮助`
- `标签`
- `笔记`
- `预览`
- `编辑器`
- `全屏`
- `返回列表`
- `退出登录`

如需修改，必须同步更新 README、帮助浮层和相关测试。

## 测试要求

相关行为变更时，至少应同步维护以下测试：

- 折叠 / 展开态高度测试
- 渲染层级测试
- 宽度断点测试
- `Esc` 回退优先级测试
- `Tab / Shift+Tab` pane 遍历测试
- 预览与编辑器状态恢复测试
- 文案与默认键位一致性测试
