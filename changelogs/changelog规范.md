# Changelog 撰写规范

## 目标
- `changelogs` 用于记录对仓库协作有价值的开发进展，而不是逐字拷贝 Git 历史
- 日更聚焦“目标日期做了什么”，周更聚焦“这一周推进到了哪里”
- 所有内容默认使用中文撰写，保留必要的英文专有名词、代码标识符和子项目名

## 时间边界
- `changelog` 默认只记录“昨天 23:59:59（含）之前”已经发生的提交，不记录当前自然日尚未结束时的当日进展
- 今天执行更新时，`daily` 最晚只更新到昨天对应的 `yyyyMMdd.md`
- 今天执行更新时，`weekly` 若本周尚未结束，`## 说明` 中的覆盖日期也最晚只写到昨天
- 除非用户明确要求回补历史某一天或某一周，否则不要创建、更新或汇总“今天”的 changelog
- 日更文件名中的日期表示“被记录的目标日期”，不是“执行更新命令的日期”

## 子项目标签
- 允许使用的标签：`workspace`、`weimo-server`、`weimo-react`、`weimo-cli`、`weimo-mac`
- 所有涉及“按项目名排序”的场景，都使用以下固定顺序：
- `workspace`
- `weimo-cli`
- `weimo-mac`
- `weimo-react`
- `weimo-server`
- 历史名称统一映射到当前主子项目名：
- `weimo-web` 统一记为 `weimo-react`
- `weimo-tui`、`ratatui-tree`、`ratatui-command-palette`、`treebag` 统一记为 `weimo-cli`
- 同一条提交如果同时涉及多个子项目、仓库公共基础设施、部署脚本、共享文档或工具配置，统一记为 `workspace`

## 过滤规则
- 忽略仅修改 `changelogs/` 目录的提交
- 忽略纯合并/同步类提交，例如 `Merge branch ...`、`Merge remote-tracking branch ...`
- 忽略纯发布打点或纯自动化噪音提交，例如 `chore: Release`、`auto: update N file(s)`
- 仅当文档、脚本或配置变更会直接影响开发、部署、测试或协作效率时，才作为有效进展写入 changelog

## 日更格式
- 路径：`changelogs/daily/yyyyMMdd.md`
- 仅为已经完整结束的自然日创建或更新；默认目标日期为昨天
- 结构固定为：

```md
# yyyy-mm-dd

## 摘要
- [子项目名] 当日归纳后的进展

## 提交记录
- `hash` - [子项目名] - 中文 commit message
```

- `## 摘要` 只写归纳结果，不逐条复述 commit；建议 2 到 6 条
- `## 摘要` 的每一条都必须以 `[子项目名]` 开头
- `## 摘要` 按项目名排序；同一项目下的多条摘要保持原有归纳顺序
- `## 提交记录` 先按项目名排序，再按目标日期内 Git 提交时间顺序记录
- `## 提交记录` 中的每条消息都必须改写成中文，并使用统一格式：
- ``- `hash` - [子项目名] - commit message``
- commit message 要保留动作和结果，不做机械直译，不补造仓库中不存在的事实

## 周更格式
- 路径：`changelogs/weekly/yyyyMMdd-yyyyMMdd.md`
- 周范围按自然周书写，即周一到周日
- 若本周尚未结束，可增加 `## 说明`，明确“当前汇总覆盖到哪一天”；默认最晚只覆盖到昨天
- 结构固定为：

```md
# yyyy-mm-dd ~ yyyy-mm-dd

## 说明
- 仅在周未结束时出现

## 本周重点
- [子项目名] 本周最重要的推进

## 按模块进展
### workspace
- ...

### weimo-cli
- ...

### weimo-mac
- ...

### weimo-react
- ...

### weimo-server
- ...

## 关联日更
- [yyyyMMdd](../daily/yyyyMMdd.md)
```

- `## 本周重点` 建议 3 到 6 条，每条都必须以 `[子项目名]` 开头，并按项目名排序
- `## 按模块进展` 的子标题必须且只能按以下固定顺序出现：
- `workspace`
- `weimo-cli`
- `weimo-mac`
- `weimo-react`
- `weimo-server`
- 若某个项目该周没有独立进展，也保留该小节，并写 `- 本周无独立进展`
- 周更以日更为主要输入来源，不直接把整周 commit message 重新抄一遍

## 语言与风格
- 用中文写结果导向的描述，优先表达“做了什么、改善了什么、影响了哪里”
- 避免空泛词，如“优化了一些内容”“做了若干调整”
- 摘要可以合并多条同类提交，但不要跨子项目混写；跨项目事项使用 `[workspace]`
- 组件名、类型名、命令名、配置名使用反引号包裹，例如 `MemoTagBar`、`SessionStore`、`pnpm`
- 除非有必要，不在 changelog 中写测试命令、PR 流程或与开发结果无关的过程性描述

## 维护顺序
- 先更新 `daily`，再基于 `daily` 汇总 `weekly`
- 每次例行更新时，先确认统计截止时间为昨天 `23:59:59`
- 更新历史 changelog 时，优先保证标签、过滤规则、排序规则和语气风格一致
- 新增规范后，历史 changelog 如不符合规范，应回补重写
