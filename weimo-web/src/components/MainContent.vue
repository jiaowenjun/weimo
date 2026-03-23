<template>
  <div class="main main-canvas">
    <MemoCreator ref="memoCreatorRef" />
    <PageHeader
      :title="pageTitle"
      :total-count="totalCount"
      :visible-count="visibleCount"
      :has-more="hasMore"
      :loading="listLoading"
    />
    <MemoList
      :ids-so-far="idsSoFar"
      :has-more="hasMore"
      :is-empty="isEmpty"
      :list-loading="listLoading"
      @load-more="nextPage"
      @focus-creator="focusCreator"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, ref, watch } from 'vue'

import MemoCreator from '@/components/memo/MemoCreator.vue'
import MemoList from '@/components/memo/MemoList.vue'
import PageHeader from '@/components/PageHeader.vue'

import { usePagination } from '@/composables/usePagination'
import useMemoIds from '@/composables/useMemoIds'
import useToast from '@/composables/useToast'
import { toUserMessage } from '@/utils/errorMessage'
import { devDebug } from '@/utils/devLog'

import useTreeStore from '@/stores/tree'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useMemoDeleteEventStore from '@/stores/deleteEvent'

const toast = useToast()
const { idsSoFar, totalCount, visibleCount, resetPagination, isEmpty, hasMore, nextPage } = usePagination()
const { getMemoIds, isLoading: listLoading } = useMemoIds()
const treeStore = useTreeStore()
const memoCreateEventStore = useMemoCreateEventStore()
const memoDeleteEventStore = useMemoDeleteEventStore()

const memoCreatorRef = ref<InstanceType<typeof MemoCreator>>()

const pageTitle = computed(() => {
  const tag = treeStore.selectedTag
  if (!tag) return '全部笔记'
  return tag
})

const loadIds = async (tag: string) => {
  try {
    const ids = await getMemoIds(tag)
    resetPagination(ids)
  } catch (e) {
    resetPagination([])
    toast.error(toUserMessage(e, '加载笔记列表失败'))
  }
}

watch(
  () => treeStore.selectedTag,
  async (newVal: string) => {
    devDebug(`[MainContent] 标签变化: ${newVal}`)
    await loadIds(newVal)
  },
  { immediate: true },
)

watch([() => memoCreateEventStore.event, () => memoDeleteEventStore.event], async () => {
  devDebug('[MainContent] 笔记变更，重新加载列表')
  await loadIds(treeStore.selectedTag)
})

function focusCreator() {
  memoCreatorRef.value?.focusEditor?.()
}
</script>

<style scoped lang="scss">
.main {
  grid-area: main;

  overflow: hidden;

  display: flex;
  flex-direction: column;
  gap: 1rem;
  min-height: 0;
}

.main-canvas {
  /* 主列为画布：卡片仅用于编辑器与笔记条目 */
}
</style>
