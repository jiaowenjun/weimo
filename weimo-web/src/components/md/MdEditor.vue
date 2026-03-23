<template>
  <div class="md-editor">
    <!-- 编辑器容器 -->
    <div
      ref="editorContainer"
      class="cm-wrapper"
      :class="{ 'cm-wrapper--focused': hasFocus }"
    ></div>
    <!-- 工具栏 -->
    <div class="toolbar" :class="{ 'toolbar--visible': hasFocus }">
      <span class="toolbar-left">
        <button @mousedown.prevent @click="handleBold" title="粗体 (⌘B)" class="icon-btn">
          <Bold :size="14" />
        </button>
        <button @mousedown.prevent @click="handleItalic" title="斜体 (⌘I)" class="icon-btn">
          <Italic :size="14" />
        </button>
        <button @mousedown.prevent @click="handleInlineCode" title="内联代码 (⌘E)" class="icon-btn">
          <Code :size="14" />
        </button>
      </span>
      <span class="toolbar-right">
        <button @mousedown.prevent @click="emitCancelEvent" title="取消 (Esc)" class="icon-btn">
          <X :size="14" />
        </button>
        <button @mousedown.prevent @click="emitSaveEvent" title="保存 (⌘S)" class="icon-btn">
          <Check :size="14" />
        </button>
      </span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, onBeforeUnmount, ref, watch } from 'vue'
import { Bold, Italic, Code, X, Check } from 'lucide-vue-next'

import { EditorView, minimalSetup } from 'codemirror'
import { markdown } from '@codemirror/lang-markdown'
import { keymap } from '@codemirror/view'
import { Compartment } from '@codemirror/state'

import CodeMirrorUt from '@/utils/cm'
import { oneLight } from './themeLight'
import { oneDark } from './themeOneDark'
import { createTagExtension } from './tagExtension'

import { isDark } from '@/composables/useDarkMode'

const props = withDefaults(
  defineProps<{
    initialContent: string
    /** 是否在挂载后自动聚焦 */
    autoFocus?: boolean
  }>(),
  {
    autoFocus: false,
  },
)

// 定义事件
const emit = defineEmits<{
  save: [content: string]
  update: [content: string]
  cancel: []
}>()

const editorContainer = ref<HTMLElement | null>(null)
const hasFocus = ref(false)
let view: EditorView | null = null
let codeMirrorUt: CodeMirrorUt | null = null

// 向父组件暴露属性
defineExpose({
  hasFocus,
})

// 键盘快捷键配置
const keymapExtension = keymap.of([
  {
    key: 'Ctrl-b',
    mac: 'Cmd-b',
    preventDefault: true,
    run: () => {
      handleBold()
      return true
    },
  },
  {
    key: 'Ctrl-i',
    mac: 'Cmd-i',
    preventDefault: true,
    run: () => {
      handleItalic()
      return true
    },
  },
  {
    key: 'Ctrl-e',
    mac: 'Cmd-e',
    preventDefault: true,
    run: () => {
      handleInlineCode()
      return true
    },
  },
  {
    key: 'Ctrl-s',
    mac: 'Cmd-s',
    preventDefault: true,
    run: () => {
      emitSaveEvent()
      return true
    },
  },
  {
    key: 'Escape',
    preventDefault: true,
    run: () => {
      emitCancelEvent()
      return true
    },
  },
])

const themeComp = new Compartment()
const tagComp = new Compartment()

onMounted(() => {
  view = new EditorView({
    parent: editorContainer.value!,
    doc: props.initialContent,
    extensions: [
      keymapExtension,
      minimalSetup,
      markdown(),
      tagComp.of(createTagExtension()), // 添加标签扩展
      EditorView.lineWrapping, // 启用文本自动换行
      themeComp.of(isDark.value ? oneDark : oneLight),
      EditorView.updateListener.of((update) => {
        if (update.docChanged) {
          emit('update', update.state.doc.toString())
        }
      }),
      // 监听焦点变化
      EditorView.focusChangeEffect.of((state, focusing) => {
        hasFocus.value = focusing
        return null
      }),
    ],
  })

  // 创建 CodeMirrorUt 实例
  codeMirrorUt = new CodeMirrorUt(view)
  codeMirrorUt.setPlaceholder('在此输入你的 Markdown 内容...') // 设置占位符

  // 自动聚焦（使用 rAF 确保 DOM 已渲染）
  if (props.autoFocus) {
    requestAnimationFrame(() => {
      view?.focus()
    })
  }

  // 监听主题变化，同时更新编辑器主题和标签扩展主题
  watch(isDark, (newIsDark) => {
    view?.dispatch({
      effects: [themeComp.reconfigure(newIsDark ? oneDark : oneLight)],
    })
  })
})

// 组件卸载时销毁编辑器实例
onBeforeUnmount(() => {
  if (view) {
    view.destroy()
  }
})

// 处理加粗按钮点击
const handleBold = () => {
  codeMirrorUt!.toggleSurround('**')
}

// 处理斜体按钮点击
const handleItalic = () => {
  codeMirrorUt!.toggleSurround('*')
}

// 处理行内代码按钮点击
const handleInlineCode = () => {
  codeMirrorUt!.toggleSurround('`')
}

// 处理保存
const emitSaveEvent = () => {
  emit('save', codeMirrorUt!.getContent())
  codeMirrorUt!.setContent('') // 清空内容
}

// 处理取消
const emitCancelEvent = () => {
  codeMirrorUt!.setContent(props.initialContent) // 恢复初始内容
  codeMirrorUt!.setBlur() // 取消焦点
  emit('cancel')
}
</script>

<style scoped lang="scss">
.md-editor {
  position: relative;
  overflow: hidden;

  .cm-wrapper {
    position: relative;
    padding: 0.5rem;

    :deep(.cm-editor) {
      min-height: 2rem;
      transition: min-height 0.3s ease;
    }

    &.cm-wrapper--focused {
      :deep(.cm-editor) {
        min-height: 4rem;
      }
    }
  }

  .toolbar {
    position: absolute;
    right: 0.7rem;
    bottom: 0.7rem;
    z-index: 10;

    overflow: hidden;

    border: 1px solid var(--color-border-toolbar);
    border-radius: 0.5rem;
    padding: 0.1rem;

    display: flex;
    align-items: center;
    gap: 0.5rem;

    opacity: 0;
    pointer-events: none;
    transition: opacity 0.3s ease;

    button {
      margin-left: 0.25rem;

      display: inline-flex;
      align-items: center;
      justify-content: center;
      padding: 0.25rem;

      color: var(--color-text-toolbar);

      &:first-child {
        margin-left: 0;
      }
    }

    &.toolbar--visible {
      opacity: 1;
      pointer-events: auto;
    }
  }
}

:global(.dark) .md-editor .toolbar .icon-btn {
  &:hover {
    background-color: rgba(255, 255, 255, 0.1);
  }

  &:active {
    background-color: rgba(255, 255, 255, 0.15);
  }
}
</style>
