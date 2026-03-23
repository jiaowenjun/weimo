/**
 * CodeMirror One Dark 主题配置
 *
 * 从 https://github.com/codemirror/theme-one-dark 移植
 * 基于 VS Code One Dark 主题的颜色方案，为 CodeMirror 编辑器提供暗色主题支持
 */

import { EditorView } from '@codemirror/view'
import { type Extension } from '@codemirror/state'
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language'
import { tags as t } from '@lezer/highlight'

// 使用 https://github.com/one-dark/vscode-one-dark-theme/ 作为颜色参考

/**
 * One Dark 主题颜色定义
 * 以下颜色常量定义了整个主题的配色方案
 */
const chalky = '#e5c07b', // 粉笔色 - 用于类型名称、数字等
  coral = 'var(--md-color)', // 珊瑚色 - 动态CSS变量，用于主要文本颜色
  cyan = '#56b6c2', // 青色 - 用于操作符、URL、转义字符等
  invalid = '#ffffff', // 无效代码颜色 - 白色
  // ivory = 'var(--md-color)', // 象牙色 - 动态CSS变量，用于一般文本
  ivory = 'var(--color-text)', // 象牙色 - 动态CSS变量，用于一般文本
  stone = '#e5c07b', // 石色 - 相比原版增加了亮度以提高对比度，用于注释
  malibu = '#e5c07b', // 马里布色 - 用于函数名称、标签名称
  sage = 'var(--md-color)', // 鼠尾草色 - 动态CSS变量，用于标题等符号
  whiskey = '#d19a66', // 威士忌色 - 用于常量、颜色值等
  violet = '#c678dd', // 紫色 - 用于关键字
  darkBackground = '#21252b', // 深色背景
  highlightBackground = '#2c313a', // 高亮背景色
  // background = 'var(--md-bk-color)', // 主背景 - 动态CSS变量
  background = 'var(--color-bg-panel)', // 主背景 - 动态CSS变量
  tooltipBackground = 'var(--md-bk-color)', // 工具提示背景 - 动态CSS变量
  selection = '#ceedfa33', // 选中文本背景色（半透明）
  cursor = '#528bff' // 光标颜色 - 蓝色

/**
 * 主题中使用的颜色对象
 * 导出所有颜色常量，以CSS颜色字符串的形式提供
 * 可供外部组件引用使用
 */
export const color = {
  chalky, // 粉笔色
  coral, // 珊瑚色
  cyan, // 青色
  invalid, // 无效代码颜色
  ivory, // 象牙色
  stone, // 石色
  malibu, // 马里布色
  sage, // 鼠尾草色
  whiskey, // 威士忌色
  violet, // 紫色
  darkBackground, // 深色背景
  highlightBackground, // 高亮背景
  background, // 主背景
  tooltipBackground, // 工具提示背景
  selection, // 选中文本背景
  cursor, // 光标颜色
}

/**
 * One Dark 编辑器主题样式定义
 * 使用 EditorView.theme 定义编辑器的整体外观和样式
 */
export const oneDarkTheme = EditorView.theme(
  {
    // 编辑器根元素样式
    '&': {
      color: ivory, // 默认文本颜色
      backgroundColor: background, // 背景颜色
    },

    '&.cm-focused': { outline: 'none' }, // 去掉编辑器聚焦时的默认轮廓

    // 编辑器内容区域样式
    '.cm-content': {
      caretColor: cursor, // 插入符（光标）颜色
    },

    // 光标样式 - 包括普通光标和拖拽光标
    '.cm-cursor, .cm-dropCursor': { borderLeftColor: cursor },

    // 选中文本的背景色样式 - 适用于聚焦状态和普通选择
    '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection':
      { backgroundColor: selection },

    // 面板样式（如搜索面板、替换面板等）
    '.cm-panels': { backgroundColor: darkBackground, color: ivory },
    '.cm-panels.cm-panels-top': { borderBottom: '1px solid var(--md-border-color)' }, // 顶部面板边框
    '.cm-panels.cm-panels-bottom': { borderTop: '1px solid var(--md-border-color)' }, // 底部面板边框

    // 搜索匹配结果样式
    '.cm-searchMatch': {
      backgroundColor: '#72a1ff59', // 搜索匹配项背景色（半透明蓝色）
      outline: '1px solid #457dff', // 搜索匹配项边框
    },
    '.cm-searchMatch.cm-searchMatch-selected': {
      backgroundColor: '#6199ff2f', // 当前选中的搜索匹配项背景色
    },

    // 当前行高亮样式
    '.cm-activeLine': { backgroundColor: '#ceedfa33' }, // 当前行背景色（半透明）

    // 选择匹配样式 - 当选中文本时，相同文本的高亮显示
    '.cm-selectionMatch': { backgroundColor: '#aafe661a' }, // 选择匹配项背景色（半透明绿色）

    // 括号匹配样式 - 当光标在括号附近时的高亮效果
    '&.cm-focused .cm-matchingBracket, &.cm-focused .cm-nonmatchingBracket': {
      backgroundColor: '#bad0f847', // 匹配/不匹配括号的背景色
    },

    // 行号区域（装订线）样式
    '.cm-gutters': {
      backgroundColor: background, // 行号区域背景色
      color: ivory, // 行号文字颜色
      borderRight: '1px solid', // 右侧边框
      borderColor: 'var(--md-border-color)', // 边框颜色（动态CSS变量）
    },

    // 当前行的行号高亮样式
    '.cm-activeLineGutter': {
      backgroundColor: highlightBackground, // 当前行行号区域背景色
    },

    // 代码折叠占位符样式
    '.cm-foldPlaceholder': {
      backgroundColor: 'transparent', // 透明背景
      border: 'none', // 无边框
      color: '#ddd', // 占位符文字颜色
    },

    // 工具提示样式
    '.cm-tooltip': {
      border: '1px solid var(--md-border-color)', // 工具提示边框（动态CSS变量）
      backgroundColor: tooltipBackground, // 工具提示背景色
    },

    // 工具提示箭头样式 - before伪元素（外层边框）
    '.cm-tooltip .cm-tooltip-arrow:before': {
      borderTopColor: 'transparent', // 上边框透明
      borderBottomColor: 'transparent', // 下边框透明
    },

    // 工具提示箭头样式 - after伪元素（内层填充）
    '.cm-tooltip .cm-tooltip-arrow:after': {
      borderTopColor: tooltipBackground, // 上边框使用工具提示背景色
      borderBottomColor: tooltipBackground, // 下边框使用工具提示背景色
    },

    // 自动完成工具提示样式
    '.cm-tooltip-autocomplete': {
      '& > ul > li[aria-selected]': {
        color: ivory, // 选中的自动完成项文字颜色
      },
    },
  },
  { dark: true }, // 标记为暗色主题
)

/**
 * One Dark 主题的代码语法高亮样式定义
 * 使用 HighlightStyle.define 为不同的语法元素定义颜色和样式
 */
export const oneDarkHighlightStyle = HighlightStyle.define([
  // 关键字样式 - if, for, class, function 等
  { tag: t.keyword, color: violet },

  // 名称、删除的文本、字符、属性名、宏名称
  { tag: [t.name, t.deleted, t.character, t.propertyName, t.macroName], color: coral },

  // 函数名和标签名
  { tag: [t.function(t.variableName), t.labelName], color: malibu },

  // 颜色值、常量名、标准名称
  { tag: [t.color, t.constant(t.name), t.standard(t.name)], color: whiskey },

  // 定义的名称和分隔符
  { tag: [t.definition(t.name), t.separator], color: ivory },

  // 类型名、类名、数字、变更内容、注解、修饰符、self关键字、命名空间
  {
    tag: [
      t.typeName, // 类型名称
      t.className, // 类名
      t.number, // 数字
      t.changed, // 变更的内容
      t.annotation, // 注解
      t.modifier, // 修饰符
      t.self, // self关键字
      t.namespace, // 命名空间
    ],
    color: chalky,
  },

  // 操作符、操作符关键字、URL、转义字符、正则表达式、链接、特殊字符串
  {
    tag: [t.operator, t.operatorKeyword, t.url, t.escape, t.regexp, t.link, t.special(t.string)],
    color: cyan,
  },

  // 元信息和注释
  { tag: [t.meta, t.comment], color: stone },

  // Markdown 相关样式
  { tag: t.strong, fontWeight: 'bold' }, // 粗体文本
  { tag: t.emphasis, fontStyle: 'italic' }, // 斜体文本
  { tag: t.strikethrough, textDecoration: 'line-through' }, // 删除线文本
  { tag: t.link, color: stone, textDecoration: 'underline' }, // 链接样式
  { tag: t.heading, fontWeight: 'bold', color: coral }, // 标题样式

  // 原子值、布尔值、特殊变量名
  { tag: [t.atom, t.bool, t.special(t.variableName)], color: whiskey },

  // 处理指令、字符串、插入的文本
  { tag: [t.processingInstruction, t.string, t.inserted], color: sage },

  // 无效的语法
  { tag: t.invalid, color: invalid },
])

/**
 * One Dark 主题扩展
 *
 * 这是启用 One Dark 主题的完整扩展，包含：
 * 1. 编辑器主题样式 (oneDarkTheme) - 定义编辑器整体外观
 * 2. 语法高亮样式 (oneDarkHighlightStyle) - 定义代码语法着色规则
 *
 * 使用方式：在 CodeMirror 编辑器配置中添加此扩展即可应用 One Dark 主题
 */
export const oneDark: Extension = [oneDarkTheme, syntaxHighlighting(oneDarkHighlightStyle)]
