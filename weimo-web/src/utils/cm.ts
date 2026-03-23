import { EditorView, placeholder } from '@codemirror/view'
import { Compartment, StateEffect, type Extension } from '@codemirror/state'

/**
 * 创建一个用于切换扩展的函数
 * @param view CodeMirror编辑器视图
 * @returns 返回一个切换扩展的函数
 *
 * toggleWith 函数是 CodeMirror 编辑器扩展管理的核心工具函数，它的主要作用是创建一个可以动态切换 CodeMirror 扩展的函数。
 * 具体来说，toggleWith 函数：
 *
 * 1. 接收一个 CodeMirror 的 EditorView 实例作为参数
 * 2. 创建一个 Compartment 实例，这是 CodeMirror 提供的用于动态替换配置的容器
 * 3. 返回一个闭包函数，这个闭包函数可以：
 *    - 检查当前编辑器状态中是否已存在该 Compartment
 *    - 如果存在，则使用 reconfigure 方法重新配置它
 *    - 如果不存在，则使用 StateEffect.appendConfig 将新的配置添加到编辑器中
 * 这种设计模式使得 CodeMirrorUt 类可以方便地实现多种编辑器配置的动态切换，如 tabSize、placeholder、只读状态等，而无需每次
 * 都重新创建整个编辑器实例。
 * 在 CodeMirrorUt 类中，toggleTabSize、togglePlaceholder 等方法都是基于这个函数创建的。
 */
const useCompartment = (view: EditorView) => {
  // 创建一个Compartment实例，用于动态替换扩展
  const compartment = new Compartment()

  /**
   * 切换扩展的函数
   * @param extension 要应用的扩展
   * @returns 总是返回true表示操作成功
   */
  const reconfig = (extension: Extension) => {
    if (compartment.get(view.state)) {
      // 如果已存在该compartment，则重新配置它
      // 已有抽屉，更换抽屉里的内容
      view.dispatch({ effects: compartment.reconfigure(extension) })
    } else {
      // 否则，将新的compartment添加到编辑器配置中
      // 没有抽屉，创建一个新的抽屉，放入内容，将抽屉添加到柜子
      view.dispatch({
        effects: StateEffect.appendConfig.of(compartment.of(extension)),
      })
    }
    return true
  }

  return reconfig
}

/**
 * CodeMirror工具类，封装了对CodeMirror编辑器的常用操作
 */
export default class CodeMirrorUt {
  /** CodeMirror编辑器视图实例 */
  view: EditorView

  /** 切换placeholder的执行方法 */
  private configPlaceholder: (extension: Extension) => boolean

  /**
   * 设置全部的扩展
   * @param extensions 要设置的扩展数组
   */
  configExtensions: (extensions: Extension[]) => void

  /**
   * 切换编辑器的禁用状态
   * @param extensions 禁用状态相关的扩展
   */
  configDisabled: (extensions: Extension[]) => void

  /**
   * 构造函数，初始化CodeMirror工具类
   * @param view CodeMirror编辑器视图实例
   */
  constructor(view: EditorView) {
    this.view = view

    // 初始化各种切换函数
    this.configPlaceholder = useCompartment(this.view)
    this.configExtensions = useCompartment(this.view)
    this.configDisabled = useCompartment(this.view)
  }

  /**
   * 获取编辑器当前的文本内容
   * @returns 编辑器中的文本内容
   */
  getContent() {
    return this.view.state.doc.toString()
  }

  /**
   * 设置编辑器的内容
   *
   * @param insert 待插入的内容
   * @param from 插入的开始位置，默认为0（文档开始）
   * @param to 插入的结束位置，默认为文档末尾
   */
  setContent(insert: string, from = 0, to = this.view.state.doc.length) {
    this.view.dispatch({
      changes: {
        from,
        to,
        insert,
      },
    })
  }

  /**
   * 获取当前选中的文本
   * @returns 选中的文本内容
   */
  getSelectedText() {
    const { from, to } = this.view.state.selection.main
    return this.view.state.sliceDoc(from, to)
  }

  setSelection(from: number, to: number) {
    this.view.dispatch({
      selection: {
        anchor: from,
        head: to,
      },
    })
  }

  replaceSelection(text: string, selectAfter: boolean = true) {
    const { from } = this.view.state.selection.main
    this.view.dispatch(this.view.state.replaceSelection(text))
    if (selectAfter) {
      this.setSelection(from, from + text.length)
    }
    this.view.focus()
  }

  replaceRange(text: string, from: number, to: number, selectAfter = true) {
    this.setContent(text, from, to)
    if (selectAfter) {
      this.setSelection(from, from + text.length)
    }
    this.view.focus()
  }

  /**
   * 设置编辑器是否禁用
   * @param disable 是否禁用编辑器
   */
  setDisabled(disable: boolean) {
    this.configDisabled([EditorView.editable.of(!disable)])
  }

  /**
   * 设置编辑器的占位符文本
   *
   * @param t 占位符文本内容
   */
  setPlaceholder(t: string) {
    this.configPlaceholder(placeholder(t))
  }

  /**
   * 扩大选区，如果选区前后是指定的surround，则扩大选区范围
   * @param surround 用于扩大的环绕字符
   */
  expandSelection(surround: string) {
    const len = surround.length
    // 长度为0，直接返回
    if (len === 0) return

    const { from, to } = this.view.state.selection.main
    const left = from - len
    const right = to + len
    // 如果在文档边界之外，直接返回
    if (left < 0 || right > this.view.state.doc.length) return

    const docText = this.view.state.doc.toString()
    // 向左看
    const beforeText = docText.slice(left, from)
    // 向右看
    const afterText = docText.slice(to, right)
    // 如果前后都是指定的surround，则扩大选区范围
    if (beforeText === surround && afterText === surround) {
      this.setSelection(from - len, to + len)
    }
  }

  /**
   * 切换选中文本的加粗、斜体等格式
   */
  toggleSurround(surround: string) {
    const len = surround.length

    // 如果前后被 ** 包围，则先扩大选区
    this.expandSelection(surround)

    const selectedText = this.getSelectedText()
    if (selectedText) {
      if (selectedText.startsWith(surround) && selectedText.endsWith(surround)) {
        // 如果选中的文本已经是加粗格式，则去掉加粗标记
        this.replaceSelection(selectedText.slice(len, -len))
      } else {
        // 否则，添加加粗标记
        this.replaceSelection(`${surround}${selectedText}${surround}`)
      }
    } else {
      // 插入加粗标记，光标前进 4 个位置
      this.replaceSelection(`${surround}${surround}`, false)
      const { from } = this.view.state.selection.main
      // 光标退回到中间位置
      this.setSelection(from - len, from - len)
    }
  }

  /** 让编辑器失去焦点 */
  setBlur() {
    this.view.contentDOM.blur()
  }

  /** 让编辑器获得焦点 */
  setFocus() {
    this.view.contentDOM.focus()
  }

  /** 判断编辑器是否获得焦点 */
  isFocused() {
    return this.view.hasFocus
  }
}
