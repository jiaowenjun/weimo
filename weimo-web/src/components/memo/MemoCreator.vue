<template>
  <div
    class="memo-creator surface-card"
    :class="{ 'memo-creator--focused': editorRef?.hasFocus, 'surface-card--interactive': true }"
  >
    <MdEditor ref="editorRef" :initial-content="''" :saving="saving" @save="onSave" />
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import MdEditor from '@/components/md/MdEditor.vue'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useToast from '@/composables/useToast'
import { Memo } from '@/types/memo'
import { createMemo } from '@/service/memo'
import { toUserMessage } from '@/utils/errorMessage'
import { devDebug } from '@/utils/devLog'

const editorRef = ref<InstanceType<typeof MdEditor>>()
const memoCreateEventStore = useMemoCreateEventStore()
const toast = useToast()
const saving = ref(false)

const onSave = async (content: string) => {
  saving.value = true
  try {
    const memoCreate = Memo.parseContentWithTags(content)
    const id = await createMemo(memoCreate)
    devDebug(`[MemoCreator] 创建新笔记 ${id}`)
    memoCreateEventStore.trigger(id)
    toast.success('笔记已保存')
  } catch (e) {
    toast.error(toUserMessage(e, '保存失败'))
  } finally {
    saving.value = false
  }
}

defineExpose({
  focusEditor: () => editorRef.value?.focus(),
})
</script>

<style scoped lang="scss">
.memo-creator {
  overflow: hidden;

  &.memo-creator--focused {
    border-color: var(--color-border-panel-hl);
  }
}
</style>
