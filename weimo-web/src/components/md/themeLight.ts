/**
 * 从 https://github.com/codemirror/theme-one-dark 修改而来
 * 这个文件定义了 CodeMirror 编辑器的浅色主题样式
 */
import { EditorView } from '@codemirror/view'
import { type Extension } from '@codemirror/state'
import { HighlightStyle, syntaxHighlighting } from '@codemirror/language'
import { tags as t } from '@lezer/highlight'

// 定义主题使用的颜色变量
const chalky = '#e5c07b', // 浅黄色，用于类名、类型名等
  coral = 'var(--md-color)', // 珊瑚色，使用全局变量，用于名称、属性名等
  cyan = '#56b6c2', // 青色，用于操作符、URL等
  invalid = '#fff', // 白色，用于无效代码
  // ivory = '#3f4a54', // 象牙色，用于默认文本
  ivory = 'var(--color-text)', // 象牙色，用于默认文本
  stone = '#2d8cf0', // 石头色，用于元数据、注释
  malibu = '#2d8cf0', // 马里布蓝，用于函数名
  sage = '#3f4a54', // 鼠尾草色，用于标题等符号
  whiskey = '#d19a66', // 威士忌色，用于常量、布尔值
  violet = '#c678dd', // 紫罗兰色，用于关键字
  darkBackground = '#f6f6f6', // 深色背景，用于面板
  highlightBackground = '#ceedfa33', // 高亮背景，用于活动行
  // background = 'var(--md-bk-color)', // 背景色，使用全局变量
  background = 'var(--color-bg-panel)', // 背景色，使用全局变量
  tooltipBackground = 'var(--md-bk-color)', // 提示背景，使用全局变量
  selection = '#bad5fa', // 选择区域颜色
  cursor = '#3f4a54' // 光标颜色

/// 主题中使用的颜色，以CSS颜色字符串形式导出
export const color = {
  chalky,
  coral,
  cyan,
  invalid,
  ivory,
  stone,
  malibu,
  sage,
  whiskey,
  violet,
  darkBackground,
  highlightBackground,
  background,
  tooltipBackground,
  selection,
  cursor,
}

/// One Light 编辑器主题样式定义
export const oneLightTheme = EditorView.theme(
  {
    '&': {
      color: ivory, // 编辑器文本颜色
      backgroundColor: background, // 编辑器背景色
    },

    '&.cm-focused': { outline: 'none' }, // 去掉编辑器聚焦时的默认轮廓

    '.cm-content': {
      caretColor: cursor, // 插入符号（光标）颜色
    },

    '.cm-cursor, .cm-dropCursor': { borderLeftColor: cursor }, // 光标和拖放光标的左边框颜色
    '&.cm-focused > .cm-scroller > .cm-selectionLayer .cm-selectionBackground, .cm-selectionBackground, .cm-content ::selection':
      { backgroundColor: selection }, // 选中文本的背景色

    '.cm-panels': { backgroundColor: darkBackground, color: ivory }, // 面板背景和文本颜色
    '.cm-panels.cm-panels-top': { borderBottom: '1px solid var(--md-border-color)' }, // 顶部面板底部边框
    '.cm-panels.cm-panels-bottom': { borderTop: '1px solid var(--md-border-color)' }, // 底部面板顶部边框

    '.cm-searchMatch': {
      backgroundColor: '#72a1ff59', // 搜索匹配项背景色
      outline: '1px solid #457dff', // 搜索匹配项轮廓
    },
    '.cm-searchMatch.cm-searchMatch-selected': {
      backgroundColor: '#6199ff2f', // 当前选中的搜索匹配项背景色
    },

    '.cm-activeLine': { backgroundColor: '#ceedfa33' }, // 当前活动行背景色
    '.cm-selectionMatch': { backgroundColor: '#aafe661a' }, // 选择匹配项背景色

    '&.cm-focused .cm-matchingBracket, &.cm-focused .cm-nonmatchingBracket': {
      backgroundColor: '#bad0f847', // 匹配和不匹配括号的背景色
    },

    '.cm-gutters': {
      backgroundColor: background, // 行号区域背景色
      color: ivory, // 行号文本颜色
      borderRight: '1px solid', // 行号区域右边框
      borderColor: 'var(--md-border-color)', // 边框颜色使用全局变量
    },

    '.cm-activeLineGutter': {
      backgroundColor: highlightBackground, // 当前行的行号背景色
    },

    '.cm-foldPlaceholder': {
      backgroundColor: 'transparent', // 代码折叠占位符背景色
      border: 'none', // 无边框
      color: '#ddd', // 占位符颜色
    },

    '.cm-tooltip': {
      border: '1px solid var(--md-border-color)', // 工具提示边框
      backgroundColor: tooltipBackground, // 工具提示背景色
    },
    '.cm-tooltip .cm-tooltip-arrow:before': {
      borderTopColor: 'transparent', // 工具提示箭头顶部颜色
      borderBottomColor: 'transparent', // 工具提示箭头底部颜色
    },
    '.cm-tooltip .cm-tooltip-arrow:after': {
      borderTopColor: tooltipBackground, // 工具提示箭头填充顶部颜色
      borderBottomColor: tooltipBackground, // 工具提示箭头填充底部颜色
    },
    '.cm-tooltip-autocomplete': {
      '& > ul > li[aria-selected]': {
        color: ivory, // 自动完成选中项的文本颜色
      },
    },
  },
  // { dark: true } // 注释掉了暗色主题标记，因为这是浅色主题
)

/// One Light 主题的代码高亮样式定义
export const oneLightHighlightStyle = HighlightStyle.define([
  { tag: t.keyword, color: violet }, // 关键字使用紫罗兰色
  { tag: [t.name, t.deleted, t.character, t.propertyName, t.macroName], color: coral }, // 名称、已删除内容、字符、属性名和宏名使用珊瑚色
  { tag: [t.function(t.variableName), t.labelName], color: malibu }, // 函数名和标签名使用马里布蓝
  { tag: [t.color, t.constant(t.name), t.standard(t.name)], color: whiskey }, // 颜色、常量名和标准名使用威士忌色
  { tag: [t.definition(t.name), t.separator], color: ivory }, // 定义名和分隔符使用象牙色
  {
    tag: [
      t.typeName, // 类型名
      t.className, // 类名
      t.number, // 数字
      t.changed, // 已更改内容
      t.annotation, // 注解
      t.modifier, // 修饰符
      t.self, // self关键字
      t.namespace, // 命名空间
    ],
    color: chalky, // 使用浅黄色
  },
  {
    tag: [
      t.operator, // 操作符
      t.operatorKeyword, // 操作符关键字
      t.url, // URL
      t.escape, // 转义字符
      t.regexp, // 正则表达式
      t.link, // 链接
      t.special(t.string), // 特殊字符串
    ],
    color: cyan, // 使用青色
  },
  { tag: [t.meta, t.comment], color: stone }, // 元数据和注释使用石头色
  { tag: t.strong, fontWeight: 'bold' }, // 粗体文本
  { tag: t.emphasis, fontStyle: 'italic' }, // 斜体文本
  { tag: t.strikethrough, textDecoration: 'line-through' }, // 删除线文本
  { tag: t.link, color: stone, textDecoration: 'underline' }, // 链接使用下划线和石头色
  { tag: t.heading, fontWeight: 'bold', color: coral }, // 标题使用粗体和珊瑚色
  { tag: [t.atom, t.bool, t.special(t.variableName)], color: whiskey }, // 原子、布尔值和特殊变量名使用威士忌色
  { tag: [t.processingInstruction, t.string, t.inserted], color: sage }, // 处理指令、字符串和插入内容使用鼠尾草色
  { tag: t.invalid, color: invalid }, // 无效代码使用白色
])

/// 启用 One Light 主题的扩展（包括编辑器主题和高亮样式）
export const oneLight: Extension = [oneLightTheme, syntaxHighlighting(oneLightHighlightStyle)]
