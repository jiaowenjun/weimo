// CodeMirror 标签扩展
// 该扩展用于在 Markdown 编辑器中识别和高亮显示标签语法

import type { Extension } from '@codemirror/state'
import type { DecorationSet, ViewUpdate } from '@codemirror/view'
import type { CompletionContext } from '@codemirror/autocomplete'
import { RangeSetBuilder } from '@codemirror/state'
import { ViewPlugin, Decoration, EditorView } from '@codemirror/view'
import { keymap } from '@codemirror/view'
import { autocompletion, completionKeymap, moveCompletionSelection } from '@codemirror/autocomplete'
import useTreeStore from '@/stores/tree'

/**
 * 标签正则表达式，用于匹配标签语法
 *
 * 匹配模式：#标签名 或 #父标签/子标签/孙标签 等层级结构
 *
 * 正则解释：
 * - `#` : 必须以井号开头
 * - `[\p{L}\p{N}_-]+` : 第一层标签名，支持 Unicode 字母、数字、下划线、连字符
 * - `(?:\/[\p{L}\p{N}_-]+)*` : 可选的子标签部分（非捕获组）
 * - `\/*` : 可选的结尾斜杠
 * - `g` : 全局匹配
 * - `u` : Unicode 模式，启用 Unicode 字符类支持
 */
const tagRegex = /#[\p{L}\p{N}_-]+(?:\/[\p{L}\p{N}_-]+)*\/*/gu

/**
 * 创建标签装饰器
 */
const tagDecoration = Decoration.mark({
  class: 'cm-tag',
  attributes: {
    title: '标签',
  },
})

/**
 * 查找文档的最后一行非空白行
 * @param doc 文档对象
 * @returns 最后一行非空白行，如果没有则返回 null
 */
function findLastNonEmptyLine(doc: { lines: number; line: (n: number) => any }) {
  for (let i = doc.lines; i >= 1; i--) {
    const line = doc.line(i)
    if (line.text.trim().length > 0) {
      return line
    }
  }
  return null
}

/**
 * 在指定行中查找标签并创建装饰
 * @param line 要扫描的行
 * @param builder 装饰构建器
 */
function decorateTagsInLine(
  line: { from: number; text: string },
  builder: RangeSetBuilder<Decoration>,
) {
  // 重置正则表达式的 lastIndex，确保从行首开始匹配
  tagRegex.lastIndex = 0
  let match

  while ((match = tagRegex.exec(line.text)) !== null) {
    const from = line.from + match.index
    const to = from + match[0].length
    builder.add(from, to, tagDecoration)
  }
}

/**
 * 创建标签插件
 */
const tagPlugin = ViewPlugin.fromClass(
  class {
    decorations: DecorationSet

    constructor(view: EditorView) {
      this.decorations = this.buildDecorations(view)
    }

    update(update: ViewUpdate) {
      if (update.docChanged) {
        this.decorations = this.buildDecorations(update.view)
      }
    }

    buildDecorations(view: EditorView) {
      const builder = new RangeSetBuilder<Decoration>()
      const doc = view.state.doc

      if (doc.lines > 0) {
        const lastNonEmptyLine = findLastNonEmptyLine(doc)
        if (lastNonEmptyLine) {
          decorateTagsInLine(lastNonEmptyLine, builder)
        }
      }

      return builder.finish()
    }
  },
  {
    decorations: (v) => v.decorations,
  },
)

/**
 * CSS 样式主题定义
 */
const theme = EditorView.theme({
  '.cm-tag': {
    padding: '2px 4px',
    border: '1px solid var(--color-border-tag)',
    borderRadius: '0.5rem',
    fontSize: '0.8rem',
  },
  // 为自定义的 tag 类型添加图标
  '.cm-completionIcon-tag::after': {
    content: '"️#"',
    fontSize: '1rem',
  },
})

/**
 * 处理空格键，自动清除标签末尾的斜杠
 */
const spaceKeyHandler = keymap.of([
  {
    key: 'Space',
    run: (view) => {
      const { state } = view
      const { selection } = state
      const pos = selection.main.head
      const line = state.doc.lineAt(pos)
      const cursorPosInLine = pos - line.from
      const textBeforeCursor = line.text.slice(0, cursorPosInLine)

      // 检查光标前的文本是否匹配标签且以 / 结尾
      const tagMatch = textBeforeCursor.match(/#[\p{L}\p{N}_-]+(?:\/[\p{L}\p{N}_-]+)*\/+$/u)

      if (tagMatch) {
        const trailingSlashes = tagMatch[0].match(/\/+$/)?.[0]

        if (trailingSlashes) {
          // 删除末尾的斜杠并插入空格
          const from = pos - trailingSlashes.length
          view.dispatch({
            changes: { from, to: pos, insert: ' ' },
            selection: { anchor: from + 1 },
          })
          return true
        }
      }

      // 插入空格
      view.dispatch(state.replaceSelection(' '))
      return true
    },
  },
])

const treeStore = useTreeStore()

const getCandidateTags = (path: string): string[] => {
  const node = treeStore.getNodeByPath(path)
  if (node) {
    return node.children.map((child) => child.tag.split('/').pop() || child.tag)
  }
  return []
}

/**
 * 标签自动补全函数
 */
function tagCompletion(context: CompletionContext) {
  const { state, pos } = context
  const line = state.doc.lineAt(pos)
  const textBeforeCursor = line.text.slice(0, pos - line.from)

  // 情况1: 检查光标前是否刚输入 # 字符（用于根级标签）
  const rootMatch = textBeforeCursor.match(/#$/u)

  if (rootMatch) {
    const from = pos - rootMatch[0].length + 1 // +1 跳过 # 字符
    const candidateTags = getCandidateTags('')

    return {
      from,
      options: candidateTags.map((tag) => ({
        label: tag,
        type: 'tag',
        info: `#${tag}`,
      })),
    }
  }

  // 情况2: 检查光标前是否在标签后输入了 / 字符（用于子标签）
  const subTagMatch = textBeforeCursor.match(/#[\p{L}\p{N}_-]+(?:\/[\p{L}\p{N}_-]+)*\/$/u)

  if (subTagMatch) {
    // 提取完整的父标签路径（去掉 # 和最后的 / 及后续内容）
    const fullMatch = subTagMatch[0]

    const lastSlashIndex = fullMatch.lastIndexOf('/')
    const parentPath = fullMatch.slice(1, lastSlashIndex) // 去掉开头的 # 和最后的 /

    // 获取候选子标签
    const candidateTags = getCandidateTags(parentPath)

    // 找到最后一个 / 的位置
    const lastSlashIndexInText = textBeforeCursor.lastIndexOf('/')
    const from = line.from + lastSlashIndexInText + 1

    return {
      from,
      options: candidateTags.map((tag) => ({
        label: tag,
        type: 'tag',
        info: `#${parentPath}/${tag}`,
      })),
    }
  }

  return null
}

/**
 * 自定义键盘映射，支持 Tab 和 Shift-Tab 在补全候选项之间导航
 */
const completionKeymapExtension = keymap.of([
  {
    key: 'Tab',
    run: (view) => {
      // 如果补全面板打开，移动到下一个选项
      return moveCompletionSelection(true)(view)
    },
  },
  {
    key: 'Shift-Tab',
    run: (view) => {
      // 如果补全面板打开，移动到上一个选项
      return moveCompletionSelection(false)(view)
    },
  },
])

/**
 * 创建并导出标签扩展
 */
export function createTagExtension(): Extension {
  return [
    tagPlugin,
    theme,
    spaceKeyHandler,
    completionKeymapExtension,
    autocompletion({
      override: [tagCompletion],
      activateOnTyping: true,
    }),
  ]
}
