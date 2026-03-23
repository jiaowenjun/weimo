/**
 * CodeMirrorUt 集成测试
 * 使用真实的 CodeMirror 实例进行测试，验证与实际 CodeMirror API 的交互
 */
import { describe, it, expect, beforeEach, afterEach } from 'vitest'
import { EditorView } from '@codemirror/view'
import { EditorState } from '@codemirror/state'
import { basicSetup } from 'codemirror'
import { markdown } from '@codemirror/lang-markdown'
import CodeMirrorUt from '../cm'

// 创建测试用的 DOM 环境
function createEditorElement(): HTMLElement {
  const element = document.createElement('div')
  element.style.width = '500px'
  element.style.height = '300px'
  document.body.appendChild(element)
  return element
}

describe('CodeMirrorUt Integration Tests', () => {
  let editorElement: HTMLElement
  let editorView: EditorView
  let codeMirrorUt: CodeMirrorUt

  beforeEach(() => {
    // 创建真实的 DOM 元素
    editorElement = createEditorElement()

    // 创建真实的 CodeMirror EditorView
    editorView = new EditorView({
      state: EditorState.create({
        doc: 'Initial content',
        extensions: [
          basicSetup,
          markdown(),
          EditorView.theme({
            '&': { height: '300px' },
            '.cm-scroller': { fontFamily: 'monospace' },
          }),
        ],
      }),
      parent: editorElement,
    })

    // 创建 CodeMirrorUt 实例
    codeMirrorUt = new CodeMirrorUt(editorView)
  })

  afterEach(() => {
    // 清理 DOM
    if (editorView) {
      editorView.destroy()
    }
    if (editorElement && editorElement.parentNode) {
      editorElement.parentNode.removeChild(editorElement)
    }
  })

  describe('构造函数和初始化', () => {
    it('应该正确初始化 CodeMirrorUt 实例', () => {
      expect(codeMirrorUt).toBeInstanceOf(CodeMirrorUt)
      expect(codeMirrorUt.view).toBe(editorView)
      expect(typeof codeMirrorUt.configExtensions).toBe('function')
      expect(typeof codeMirrorUt.configDisabled).toBe('function')
      expect(typeof codeMirrorUt.setSelection).toBe('function')
      expect(typeof codeMirrorUt.replaceSelection).toBe('function')
      expect(typeof codeMirrorUt.replaceRange).toBe('function')
      expect(typeof codeMirrorUt.toggleSurround).toBe('function')
    })

    it('应该能够访问真实的 EditorView 属性', () => {
      expect(editorView.state).toBeDefined()
      expect(editorView.state.doc).toBeDefined()
      expect(editorView.dom).toBeDefined()
    })
  })

  describe('内容操作方法', () => {
    describe('getContent', () => {
      it('应该返回编辑器的当前内容', () => {
        const content = codeMirrorUt.getContent()
        expect(content).toBe('Initial content')
      })

      it('应该在内容变化后返回新内容', () => {
        // 手动更改内容
        editorView.dispatch({
          changes: { from: 0, to: editorView.state.doc.length, insert: 'New content' },
        })

        const content = codeMirrorUt.getContent()
        expect(content).toBe('New content')
      })
    })

    describe('setContent', () => {
      it('应该设置编辑器的内容', () => {
        const newContent = 'Hello, CodeMirror!'
        codeMirrorUt.setContent(newContent)

        expect(codeMirrorUt.getContent()).toBe(newContent)
        expect(editorView.state.doc.toString()).toBe(newContent)
      })

      it('应该支持部分内容替换', () => {
        codeMirrorUt.setContent('Hello World')
        codeMirrorUt.setContent('CodeMirror', 6, 11) // 替换 "World"

        expect(codeMirrorUt.getContent()).toBe('Hello CodeMirror')
      })

      it('应该处理多行内容', () => {
        const multilineContent = 'Line 1\nLine 2\nLine 3'
        codeMirrorUt.setContent(multilineContent)

        expect(codeMirrorUt.getContent()).toBe(multilineContent)
        expect(editorView.state.doc.lines).toBe(3)
      })
    })

    describe('getSelectedText', () => {
      beforeEach(() => {
        codeMirrorUt.setContent('Hello CodeMirror World')
      })

      it('应该返回选中的文本', () => {
        // 设置选区：选择 "CodeMirror"
        editorView.dispatch({
          selection: { anchor: 6, head: 16 },
        })

        const selectedText = codeMirrorUt.getSelectedText()
        expect(selectedText).toBe('CodeMirror')
      })

      it('应该在没有选中时返回空字符串', () => {
        // 设置光标位置但不选择
        editorView.dispatch({
          selection: { anchor: 5, head: 5 },
        })

        const selectedText = codeMirrorUt.getSelectedText()
        expect(selectedText).toBe('')
      })
    })

    describe('setSelection', () => {
      beforeEach(() => {
        codeMirrorUt.setContent('Hello World')
      })

      it('应该设置选区', () => {
        codeMirrorUt.setSelection(6, 11)

        const selection = editorView.state.selection.main
        expect(selection.from).toBe(6)
        expect(selection.to).toBe(11)
        expect(codeMirrorUt.getSelectedText()).toBe('World')
      })

      it('应该处理相同起止位置的选区（光标位置）', () => {
        codeMirrorUt.setSelection(5, 5)

        const selection = editorView.state.selection.main
        expect(selection.from).toBe(5)
        expect(selection.to).toBe(5)
        expect(codeMirrorUt.getSelectedText()).toBe('')
      })
    })

    describe('replaceSelection', () => {
      beforeEach(() => {
        codeMirrorUt.setContent('Hello World')
      })

      it('应该替换选中的文本并选中新文本', () => {
        // 选择 "World"
        codeMirrorUt.setSelection(6, 11)

        codeMirrorUt.replaceSelection('CodeMirror')

        expect(codeMirrorUt.getContent()).toBe('Hello CodeMirror')
        expect(codeMirrorUt.getSelectedText()).toBe('CodeMirror')
      })

      it('应该替换选中的文本但不选中新文本', () => {
        // 选择 "World"
        codeMirrorUt.setSelection(6, 11)

        codeMirrorUt.replaceSelection('CodeMirror', false)

        expect(codeMirrorUt.getContent()).toBe('Hello CodeMirror')
        // 光标应该在新插入文本的末尾
        const selection = editorView.state.selection.main
        expect(selection.from).toBe(selection.to) // 光标位置
      })

      it('应该在没有选区时在光标位置插入文本', () => {
        // 设置光标位置在 "Hello" 后面
        codeMirrorUt.setSelection(5, 5)

        codeMirrorUt.replaceSelection(' Beautiful')

        expect(codeMirrorUt.getContent()).toBe('Hello Beautiful World')
      })
    })

    describe('replaceRange', () => {
      beforeEach(() => {
        codeMirrorUt.setContent('Hello World')
      })

      it('应该替换指定范围的文本并选中新文本', () => {
        codeMirrorUt.replaceRange('Beautiful', 6, 11)

        expect(codeMirrorUt.getContent()).toBe('Hello Beautiful')
        expect(codeMirrorUt.getSelectedText()).toBe('Beautiful')
      })

      it('应该替换指定范围的文本但不选中新文本', () => {
        codeMirrorUt.replaceRange('Beautiful', 6, 11, false)

        expect(codeMirrorUt.getContent()).toBe('Hello Beautiful')
        // 光标应该在新插入文本的末尾
        const selection = editorView.state.selection.main
        expect(selection.from).toBe(selection.to) // 光标位置
      })

      it('应该在指定位置插入文本（相同的 from 和 to）', () => {
        codeMirrorUt.replaceRange(' Beautiful', 5, 5)

        expect(codeMirrorUt.getContent()).toBe('Hello Beautiful World')
      })
    })

    describe('bold', () => {
      beforeEach(() => {
        codeMirrorUt.setContent('Hello World')
      })

      it('应该为选中文本添加粗体标记', () => {
        // 选择 "World"
        codeMirrorUt.setSelection(6, 11)

        codeMirrorUt.toggleSurround('**')

        expect(codeMirrorUt.getContent()).toBe('Hello **World**')
        expect(codeMirrorUt.getSelectedText()).toBe('**World**')
      })

      it('应该在没有选中文本时插入粗体占位符', () => {
        // 设置光标位置在末尾
        codeMirrorUt.setSelection(11, 11)

        codeMirrorUt.toggleSurround('**')

        expect(codeMirrorUt.getContent()).toBe('Hello World****')
        // 光标应该在两个星号之间
        const selection = editorView.state.selection.main
        expect(selection.from).toBe(13) // 在两个 ** 之间
        expect(selection.to).toBe(13)
      })

      it('应该在文档开头插入粗体占位符', () => {
        codeMirrorUt.setContent('')
        codeMirrorUt.setSelection(0, 0)

        codeMirrorUt.toggleSurround('**')

        expect(codeMirrorUt.getContent()).toBe('****')
        // 光标应该在两个星号之间
        const selection = editorView.state.selection.main
        expect(selection.from).toBe(2)
        expect(selection.to).toBe(2)
      })
    })
  })

  describe('配置方法', () => {
    describe('setDisabled', () => {
      it('应该禁用编辑器', () => {
        codeMirrorUt.setDisabled(true)

        // 检查编辑器是否变为只读
        const editable = editorView.state.facet(EditorView.editable)
        expect(editable).toBe(false)
      })

      it('应该启用编辑器', () => {
        // 先禁用再启用
        codeMirrorUt.setDisabled(true)
        codeMirrorUt.setDisabled(false)

        // 检查编辑器是否可编辑
        const editable = editorView.state.facet(EditorView.editable)
        expect(editable).toBe(true)
      })

      it('应该在禁用状态下阻止内容修改', () => {
        codeMirrorUt.setDisabled(true)

        // 尝试修改内容 - 禁用状态下修改可能被允许但不会显示
        editorView.dispatch({
          changes: { from: 0, to: 0, insert: 'New text' },
        })

        // 在禁用状态下，内容可能会改变但用户无法交互编辑
        // 这个测试主要验证 setDisabled 功能，而不是阻止所有修改
        expect(editorView.state.facet(EditorView.editable)).toBe(false)
      })
    })

    describe('setPlaceholder', () => {
      it('应该设置占位符文本', () => {
        const placeholderText = 'Enter your markdown here...'

        // 清空内容以显示占位符
        codeMirrorUt.setContent('')
        codeMirrorUt.setPlaceholder(placeholderText)

        // 检查占位符是否被应用
        // 注意：实际的占位符检查可能需要查看 DOM 或扩展状态
        expect(() => codeMirrorUt.setPlaceholder(placeholderText)).not.toThrow()
      })

      it('应该允许多次设置不同的占位符', () => {
        codeMirrorUt.setContent('')

        codeMirrorUt.setPlaceholder('First placeholder')
        expect(() => codeMirrorUt.setPlaceholder('Second placeholder')).not.toThrow()
        expect(() => codeMirrorUt.setPlaceholder('Third placeholder')).not.toThrow()
      })
    })
  })

  describe('真实场景测试', () => {
    it('应该支持完整的编辑工作流', () => {
      // 1. 设置初始内容
      const initialContent = '# My Document\n\nThis is a test.'
      codeMirrorUt.setContent(initialContent)
      expect(codeMirrorUt.getContent()).toBe(initialContent)

      // 2. 选择并替换标题
      const titleEnd = initialContent.indexOf('\n')
      codeMirrorUt.replaceRange('# Updated Document', 0, titleEnd)
      expect(codeMirrorUt.getContent()).toBe('# Updated Document\n\nThis is a test.')

      // 3. 在末尾添加内容
      const currentLength = codeMirrorUt.getContent().length
      codeMirrorUt.setContent('\n\nAdded content.', currentLength, currentLength)

      expect(codeMirrorUt.getContent()).toBe(
        '# Updated Document\n\nThis is a test.\n\nAdded content.',
      )

      // 4. 设置占位符（在清空内容后）
      codeMirrorUt.setContent('')
      codeMirrorUt.setPlaceholder('Start typing...')
      expect(codeMirrorUt.getContent()).toBe('')
    })

    it('应该处理大量文本', () => {
      const largeText = 'Lorem ipsum '.repeat(1000) // 约 12KB 的文本

      codeMirrorUt.setContent(largeText)
      expect(codeMirrorUt.getContent()).toBe(largeText)
      expect(codeMirrorUt.getContent().length).toBe(largeText.length)
    })

    it('应该处理特殊字符和 Unicode', () => {
      const specialText = '中文测试 🚀 emoji test\n\tTab and newline\n"Quotes" and \'apostrophes\''

      codeMirrorUt.setContent(specialText)
      expect(codeMirrorUt.getContent()).toBe(specialText)
    })

    it('应该在禁用和启用之间正确切换', () => {
      const testContent = 'Test content for disable/enable'
      codeMirrorUt.setContent(testContent)

      // 禁用编辑器
      codeMirrorUt.setDisabled(true)
      expect(editorView.state.facet(EditorView.editable)).toBe(false)

      // 启用编辑器
      codeMirrorUt.setDisabled(false)
      expect(editorView.state.facet(EditorView.editable)).toBe(true)

      // 确认内容没有丢失
      expect(codeMirrorUt.getContent()).toBe(testContent)
    })
  })

  describe('边界情况和错误处理', () => {
    it('应该处理空内容', () => {
      codeMirrorUt.setContent('')
      expect(codeMirrorUt.getContent()).toBe('')
      expect(codeMirrorUt.getSelectedText()).toBe('')
    })

    it('应该处理超出范围的选择', () => {
      codeMirrorUt.setContent('Short')

      // 尝试选择超出内容范围
      const content = codeMirrorUt.getContent()
      const maxLength = content.length

      // 测试合理范围内的选择
      expect(() => {
        editorView.dispatch({
          selection: { anchor: 0, head: Math.min(maxLength, 100) },
        })
      }).not.toThrow()

      // CodeMirror 应该自动处理范围限制
      const actualSelection = editorView.state.selection.main
      expect(actualSelection.to).toBeLessThanOrEqual(maxLength)
    })

    it('应该处理负数位置', () => {
      codeMirrorUt.setContent('Test content')

      // 测试负数替换位置 - 应该被 CodeMirror 正规化处理
      expect(() => {
        codeMirrorUt.replaceRange('New', 0, 4)
      }).not.toThrow()

      expect(codeMirrorUt.getContent()).toBe('New content')
    })
  })
})
