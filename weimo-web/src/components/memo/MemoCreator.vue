<template>
  <div class="memo-creator" :class="{ 'memo-creator--focused': editorRef?.hasFocus }">
    <MdEditor ref="editorRef" :initialContent="''" @save="onSave" />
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

const onSave = async (content: string) => {
  try {
    const memoCreate = Memo.parseContentWithTags(content)
    const id = await createMemo(memoCreate)
    devDebug(`[MemoCreator] 创建新笔记 ${id}`)
    memoCreateEventStore.trigger(id)
    toast.success('笔记已保存')
  } catch (e) {
    toast.error(toUserMessage(e, '保存失败'))
  }
}
</script>

<style scoped lang="scss">
.memo-creator {
  background-color: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel);
  border-radius: 1rem;

  &.memo-creator--focused {
    border-color: var(--color-border-panel-hl);
  }
}
</style>
