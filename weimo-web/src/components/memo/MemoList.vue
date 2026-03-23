<!-- 笔记列表组件：用于展示所有笔记的列表视图 -->
<template>
  <div class="memo-list">
    <!-- 笔记列表 -->
    <MemoView v-for="id in idsSoFar" :key="id" :id="id" />
    <div class="footer">
      <!-- 加载更多按钮 -->
      <button v-if="!isDone" class="load-more" @click="nextPage">加载更多</button>
      <!-- 没有笔记时提示信息 -->
      <span v-if="isDone" class="end-of-list">- 完 -</span>
    </div>
  </div>
</template>

<script setup lang="ts">
import { watch } from 'vue'

import MemoView from './MemoView.vue'

import { usePagination } from '@/composables/usePagination'
import useMemoIds from '@/composables/useMemoIds'

import useTreeStore from '@/stores/tree'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useMemoDeleteEventStore from '@/stores/deleteEvent'

const { idsSoFar, resetPagination, isDone, nextPage } = usePagination()
const { getMemoIds } = useMemoIds()
const treeStore = useTreeStore()
const memoCreateEventStore = useMemoCreateEventStore()
const memoDeleteEventStore = useMemoDeleteEventStore()

watch(
  () => treeStore.selectedTag,
  async (newVal: string) => {
    console.debug(`[MemoList] 监测到标签变化: ${newVal}`)
    await resetPagination(await getMemoIds(newVal))
    console.debug(`[MemoList] 已重置分页，当前笔记ID列表: ${idsSoFar.value}`)
  },
  { immediate: true },
)

watch([() => memoCreateEventStore.event, () => memoDeleteEventStore.event], async () => {
  console.debug('[MemoList] 监测到笔记创建/删除事件，重新加载笔记列表')
  await resetPagination(await getMemoIds(treeStore.selectedTag))
  console.debug(`[MemoList] 已重置分页，当前笔记ID列表: ${idsSoFar.value}`)
})
</script>

<style scoped lang="scss">
.memo-list {
  height: 100%;
  overflow-y: auto;

  display: flex;
  flex-direction: column;
  gap: 1rem;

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
</style>
