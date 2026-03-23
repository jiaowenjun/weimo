<!-- 笔记列表组件：用于展示所有笔记的列表视图 -->
<template>
  <div class="memo-list">
    <div v-if="listLoading" class="list-loading" aria-busy="true">
      <div v-for="n in 3" :key="n" class="skeleton-line" />
    </div>
    <template v-else>
      <div v-if="isEmpty" class="empty-state">
        <p class="empty-title">暂无笔记</p>
        <p class="empty-hint">在上方编辑器写下第一条，或使用标签筛选。</p>
      </div>
      <template v-else>
        <MemoView v-for="id in idsSoFar" :key="id" :id="id" />
        <div class="footer">
          <button v-if="hasMore" type="button" class="load-more" @click="nextPage">加载更多</button>
          <span v-else class="end-of-list">— 已加载全部 —</span>
        </div>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { watch } from 'vue'

import MemoView from './MemoView.vue'

import { usePagination } from '@/composables/usePagination'
import useMemoIds from '@/composables/useMemoIds'
import useToast from '@/composables/useToast'
import { toUserMessage } from '@/utils/errorMessage'
import { devDebug } from '@/utils/devLog'

import useTreeStore from '@/stores/tree'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useMemoDeleteEventStore from '@/stores/deleteEvent'

const toast = useToast()
const { idsSoFar, resetPagination, isEmpty, hasMore, nextPage } = usePagination()
const { getMemoIds, isLoading: listLoading } = useMemoIds()
const treeStore = useTreeStore()
const memoCreateEventStore = useMemoCreateEventStore()
const memoDeleteEventStore = useMemoDeleteEventStore()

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
    devDebug(`[MemoList] 标签变化: ${newVal}`)
    await loadIds(newVal)
  },
  { immediate: true },
)

watch([() => memoCreateEventStore.event, () => memoDeleteEventStore.event], async () => {
  devDebug('[MemoList] 笔记变更，重新加载列表')
  await loadIds(treeStore.selectedTag)
})
</script>

<style scoped lang="scss">
.memo-list {
  height: 100%;
  overflow-y: auto;

  display: flex;
  flex-direction: column;
  gap: 1rem;

  .list-loading {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    padding: 0.5rem 0;
  }

  .skeleton-line {
    height: 4.5rem;
    border-radius: 1rem;
    background: linear-gradient(
      90deg,
      var(--color-bg-panel) 0%,
      var(--color-bg-tag-hover) 50%,
      var(--color-bg-panel) 100%
    );
    background-size: 200% 100%;
    animation: shimmer 1.2s ease-in-out infinite;
  }

  .empty-state {
    text-align: center;
    padding: 2rem 1rem;
    border: 1px dashed var(--color-border-panel);
    border-radius: 1rem;
    background: var(--color-bg-panel);
  }

  .empty-title {
    font-size: 1rem;
    font-weight: 600;
    color: var(--color-text);
    margin-bottom: 0.35rem;
  }

  .empty-hint {
    font-size: 0.875rem;
    line-height: 1.5;
    color: var(--color-text-label);
  }

  .footer {
    text-align: center;
    margin: 1rem;
    margin-bottom: 3rem;

    .end-of-list {
      color: var(--color-text-label);
      font-size: 0.9rem;
    }
  }
}

@keyframes shimmer {
  0% {
    background-position: 100% 0;
  }
  100% {
    background-position: -100% 0;
  }
}
</style>
