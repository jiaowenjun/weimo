# weimo-cli 界面设计文档

本文描述当前 `weimo-cli` 实现中的界面组成、职责分工和默认跳转方式。快捷键均以仓库内默认配置为准；如果用户修改了本地 `config.toml`，实际生效键位会随配置变化。

## 1. 范围与术语

- 顶层 `Screen` 只有 3 个：`Login`、`Register`、`Workspace`。
- 编辑器和预览都不是顶层 screen，而是 `Workspace` 内部的 presentation state。
- 帮助、确认框和标签选择器属于 overlay，不属于 screen。
- 底部区域的核心模型是 `Command Dock`，不是传统“状态栏”。
- `Ctrl+C` 是全局直接退出，不属于界面跳转，但优先级高于大多数界面内按键。

当前 `Workspace` 由几类状态共同组成：

- pane focus：`Sidebar` / `MemoList` / `Preview`
- preview presentation：`Hidden` / `Docked` / `Overlay` / `Fullscreen`
- editor presentation：`Hidden` / `Overlay` / `Fullscreen`
- overlays：`Help` / `TagPicker` / `Confirm`
- command dock：`collapsed` / `expanded`

## 2. 界面清单

| 界面 | 类型 | 主要功能 | 主要区域 / 子状态 | 常见入口 |
| --- | --- | --- | --- | --- |
| 启动 / 自动登录 | 启动流程 | 读取本地会话、决定直接进工作区还是落到登录页 | 自动登录中、登录失败提示 | 程序启动 |
| 登录页 | 顶层 screen | 输入用户名和密码，提交登录，清理本地会话 | 标题区、输入区、状态区 | 启动后默认进入；注册成功后返回 |
| 注册页 | 顶层 screen | 创建账号并返回登录页 | 标题区、输入区、状态区 | 登录页 `Ctrl+G` |
| 工作区 `Workspace` | 顶层 screen | 浏览标签树、笔记列表、预览、编辑、删除、搜索 | `Sidebar`、`Memo List`、`Preview`、`Command Dock` | 登录成功；自动登录成功 |
| 标签焦点态 | Workspace 子状态 | 浏览标签树，切换当前标签 | 左侧标签树、右侧笔记列表 | `t` 且侧栏可见 |
| 笔记焦点态 | Workspace 子状态 | 浏览笔记列表、打开预览、进入编辑 | 右侧笔记列表、可选的侧栏、底部 `Command Dock` | 登录成功后的默认态 |
| 笔记搜索态 | Workspace 子状态 | 在笔记列表输入全文搜索条件并刷新当前列表 | 笔记列表顶部搜索条 | 笔记列表按 `/` |
| 标签搜索态 | Workspace 子状态 / Overlay 子状态 | 在标签树或标签选择器内搜索标签 | 搜索中的标签树 | 标签树或标签选择器按 `/` |
| 标签选择浮层 | Overlay | 在隐藏侧栏时选择标签 | 居中标签树浮层、底部 `Command Dock` | `t` 且侧栏不可见 / 窄屏 |
| 帮助浮层 | Overlay | 展示当前上下文帮助 | 单栏或双栏帮助内容 | 大多数界面按 `Ctrl+H` |
| 确认弹窗 | Overlay | 删除或丢弃编辑前确认 | 说明文案、确认 / 取消按钮 | 删除、退出脏编辑器 |
| 命令面板 | `Command Dock` 展开态 | 搜索命令并执行动作 | 输入行、候选列表 | `Ctrl+P` |
| 笔记预览 | Workspace presentation | 预览 Markdown，切换上一篇 / 下一篇 | `Docked` / `Overlay` / `Fullscreen` 预览面板 | `Space` |
| 编辑器 | Workspace presentation | 创建或编辑笔记，保存，退出 | `Overlay` / `Fullscreen` 的 Vim 风格编辑区 | `n` / `e` |
| 编辑器标签补全 | 编辑器子状态 | 在最后一行输入 `#tag` 时补全标签路径 | 光标旁候选列表 | 编辑器插入模式下自动出现 |

## 3. Workspace 结构说明

### 3.1 默认布局

- 左侧：`Sidebar`，当前只承载标签树
- 右侧：`Memo List`
- 可选第三层：`Preview`
- 底部：折叠或展开的 `Command Dock`

当前主结构中没有独立的“统计面板”；旧文档中的相关描述已经过期。

### 3.2 宽度规则

- `width >= 120`：允许 `Preview Docked`
- `90 <= width < 120`：保留侧栏，预览改为 `Overlay`
- `width < 90`：侧栏自动隐藏，`t` 改为打开 `TagPicker`
- `width >= 90`：编辑器允许 `Overlay`
- `width < 90`：编辑器直接进入 `Fullscreen`

因此当前与 UI 相关的关键断点是 `90` 和 `120`，不是旧文档中的 `80`。

### 3.3 Command Dock

`Command Dock` 同时承担两层职责：

- 折叠态：显示当前上下文和最关键的快捷键提示
- 展开态：提供命令搜索、候选列表和执行入口

它不是传统状态栏，不承担业务状态回显，也不替代帮助浮层。

## 4. 核心界面说明

### 4.1 登录页

- 功能：输入账号密码、登录、清理本地会话、跳去注册页
- 布局：上方标题框，中间输入框，下方状态区
- 默认跳转键：
  - `Enter`：提交登录，成功后进入 `Workspace`
  - `Ctrl+G`：进入注册页
  - `q`：退出程序

### 4.2 注册页

- 功能：输入用户名、密码、昵称并提交注册
- 布局：上方标题框，中间三行输入，下方状态区
- 默认跳转键：
  - `Esc`：返回登录页
  - `Enter`：提交注册，成功后返回登录页

### 4.3 标签树 / 标签选择器

- 功能：在树形标签结构中移动、展开、折叠、搜索和激活标签
- 共享交互：
  - `j / k`：上下移动
  - `J / K`：切换同级标签
  - `← / → / h / l / Space`：折叠 / 展开 / 父子切换
  - `Enter`：选择标签
  - `/`：进入标签搜索态
- 差异：
  - 侧栏中的标签树按 `Esc` 返回笔记列表
  - `TagPicker` 非搜索态按 `Esc` 关闭浮层；搜索态下 `Esc` 仅取消搜索

### 4.4 笔记列表

- 功能：浏览当前标签范围下的笔记摘要，并作为预览、编辑、删除的主入口
- 搜索态仍属于同一个列表视图，不会跳去独立搜索结果页
- 关键设计：
  - `/` 打开搜索输入
  - `Enter` 应用搜索
  - 空查询等价于清除搜索
  - 若当前已选标签非空，搜索默认继承该标签范围

### 4.5 笔记预览

- 功能：以 Markdown 渲染当前笔记，支持滚动、全屏、上一篇 / 下一篇，以及直接进入新建 / 编辑 / 删除
- 布局形态：
  - 宽屏默认 `Docked`
  - 中等宽度改为 `Overlay`
  - 用户可切换 `Fullscreen`
- 关键设计：
  - 标题展示“当前篇序号 / 总数”和创建时间
  - `Home` / `End` 控制当前笔记滚动位置
  - `g g` / `G` 控制已加载笔记集合的首篇 / 末篇跳转

### 4.6 编辑器

- 功能：创建或编辑笔记正文，并在最后一行维护 `#tag/path`
- 布局形态：
  - 宽屏默认 `Editor Overlay`
  - 窄屏自动进入 `Editor Fullscreen`
- 模式：
  - 普通模式：导航、删除、复制、粘贴、命令模式入口
  - 插入模式：输入文本，`Esc` 回普通模式
  - 命令模式：执行 `:w`、`:wq`、`:q`
  - 可视模式：按选区编辑
- 关键设计：
  - `Esc` 只在普通模式下承担“退出编辑器”含义
  - 如果编辑器有未保存内容，退出会先进入“丢弃编辑确认弹窗”
  - 插入模式下输入 `#tag` 时，候选标签会以浮层方式出现在光标旁

### 4.7 帮助浮层

- 功能：根据当前上下文展示不同帮助内容
- 打开范围：登录、注册、工作区、标签选择器、预览、编辑器
- `Ctrl+H` 可打开或关闭；`Esc` 也可关闭
- 帮助内容是上下文相关的：
  - 开在 `Preview` 上方时，展示预览语义
  - 开在 `TagPicker` 上方时，展示标签选择语义
  - 不再默认回退到底层工作区语义

## 5. 状态与跳转模型

### 5.1 核心 screen 与 presentation

```mermaid
flowchart TD
    Start["启动"] -->|自动登录成功| Workspace["Workspace"]
    Start -->|无会话 / 自动登录失败| Login["Login"]

    Login -->|Ctrl+G| Register["Register"]
    Login -->|Enter 且登录成功| Workspace

    Register -->|Esc| Login
    Register -->|Enter 且注册成功| Login

    Workspace --> Preview["Preview Presentation"]
    Workspace --> Editor["Editor Presentation"]
    Workspace --> Overlays["Overlay Stack"]
```

### 5.2 Workspace 内部主流转

```mermaid
flowchart TD
    Memos["Memo List"] -->|t 且侧栏可见| Tags["Sidebar Tags"]
    Memos -->|t 且侧栏隐藏| TagPicker["TagPicker"]
    Memos -->|/| MemoSearch["Memo Search"]
    Memos -->|Space| Preview["Preview"]
    Memos -->|n / e| Editor["Editor"]
    Memos -->|d| ConfirmDelete["Confirm Delete"]

    Tags -->|Esc| Memos
    Tags -->|Enter| Memos
    Tags -->|/| TagSearch["Tag Search"]

    TagSearch -->|Esc| Tags
    TagSearch -->|Enter| Memos

    MemoSearch -->|Esc| Memos
    MemoSearch -->|Enter| Memos

    TagPicker -->|Esc| Memos
    TagPicker -->|/| PickerSearch["Picker Search"]
    TagPicker -->|Enter| Memos

    PickerSearch -->|Esc| TagPicker
    PickerSearch -->|Enter| Memos

    Preview -->|Esc| Memos
    Preview -->|n / e| Editor
    Preview -->|d| ConfirmDelete

    Editor -->|:wq| Memos
    Editor -->|:q / Esc(普通模式, 无脏数据)| Memos
    Editor -->|:q / Esc(普通模式, 有脏数据)| ConfirmDiscard["Confirm Discard"]

    ConfirmDelete -->|Enter / Esc| Memos
    ConfirmDiscard -->|Enter| Memos
    ConfirmDiscard -->|Esc| Editor
```

## 6. 默认跳转键总表

以下仅列会改变界面或上下文的默认快捷键。

| 起点 | 终点 | 默认快捷键 | 条件 / 说明 |
| --- | --- | --- | --- |
| 启动 | `Workspace` | 启动时自动触发 | 本地会话有效且自动登录成功 |
| 启动 | `Login` | 启动时自动触发 | 无会话或自动登录失败 |
| `Login` | `Register` | `Ctrl+G` | 进入注册流程 |
| `Login` | `Workspace` | `Enter` | 登录成功后跳转 |
| `Register` | `Login` | `Esc` | 主动返回 |
| `Register` | `Login` | `Enter` | 注册成功后返回 |
| `Memo List` | `Sidebar Tags` | `t` | 侧栏可见时生效 |
| `Memo List` | `TagPicker` | `t` | 侧栏隐藏或终端宽度 `< 90` |
| `Memo List` | `Memo Search` | `/` | 进入全文搜索输入 |
| `Memo List` | `Preview` | `Space` | 需选中笔记 |
| `Memo List` | `Editor` | `n` | 新建笔记 |
| `Memo List` | `Editor` | `e` | 编辑当前笔记 |
| `Memo List` | `Confirm Delete` | `d` | 删除当前笔记 |
| `Memo List` | `Login` | `L` | 退出登录 |
| `Sidebar Tags` | `Memo List` | `Esc` | 从标签树返回笔记列表 |
| `Sidebar Tags` | `Memo List` | `Enter` | 选择标签并切回笔记列表 |
| `Sidebar Tags` | `Tag Search` | `/` | 进入标签搜索 |
| `TagPicker` | `Memo List` | `Enter` | 选择标签并关闭浮层 |
| `TagPicker` | `Memo List` | `Esc` | 非搜索态关闭浮层 |
| `Preview` | `Memo List` | `Esc` | 关闭预览 |
| `Preview` | `Editor` | `n / e` | 新建或编辑并关闭预览 |
| `Preview` | `Confirm Delete` | `d` | 在预览上方打开确认 |
| `Editor` | `Memo List` | `:wq` | 保存并退出 |
| `Editor` | `Memo List` | `:q` | 仅当无未保存修改 |
| `Editor` | `Memo List` | `Esc` | 仅普通模式且无未保存修改 |
| `Editor` | `Confirm Discard` | `:q / Esc` | 普通模式且有未保存修改 |
| `Confirm Discard` | `Memo List` | `Enter` | 确认丢弃修改 |
| `Confirm Discard` | `Editor` | `Esc` | 返回编辑器 |
| 大多数界面 | `Help` | `Ctrl+H` | 上下文相关帮助 |
| `Help` | 原上下文 | `Esc / Ctrl+H` | 关闭帮助 |
| 大多数界面 | 展开态 `Command Dock` | `Ctrl+P` | 打开命令面板 |
| 展开态 `Command Dock` | 原上下文 | `Esc` | 关闭命令面板 |

## 7. 维护约定

- 凡是修改 screen / presentation / overlay 边界，必须同步更新本文档
- 凡是修改 `Command Dock` 折叠态 / 展开态规则，先更新 [`status-bar-spec.md`](./status-bar-spec.md)
- 凡是修改帮助文案、默认键位或提示优先级，先更新 [`shortcut-priority.md`](./shortcut-priority.md)
- 如果代码与文档不一致，应优先先做“现状对齐”，再继续做结构重构
