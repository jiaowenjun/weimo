<template>
  <div class="memo-creator" :class="{ 'memo-creator--focused': editorRef?.hasFocus }">
    <MdEditor ref="editorRef" :initial-content="''" @save="onSave" />
  </div>
</template>

<script setup lang="ts">
import { ref } from 'vue'
import MdEditor from '@/components/md/MdEditor.vue'
import useMemoCreateEventStore from '@/stores/saveEvent'

const editorRef = ref<InstanceType<typeof MdEditor>>()
import { Memo } from '@/types/memo'
import { createMemo } from '@/service/memo'

const memoCreateEventStore = useMemoCreateEventStore()

const onSave = async (content: string) => {
  const memoCreate = Memo.parseContentWithTags(content)
  const id = await createMemo(memoCreate)
  console.debug(`[MemoCreator] 创建新笔记 ${id}`)
  memoCreateEventStore.trigger(id)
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
