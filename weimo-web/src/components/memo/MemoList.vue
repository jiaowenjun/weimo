<!-- 笔记列表组件：用于展示所有笔记的列表视图 -->
<template>
  <div class="memo-list">
    <div v-if="listLoading" class="list-loading" aria-busy="true">
      <UiSkeleton v-for="n in 3" :key="n" variant="block" class="list-sk-block" />
    </div>
    <template v-else>
      <UiEmptyState v-if="isEmpty" title="暂无笔记" :icon="NotebookPen">
        <p class="empty-desc">
          点击「开始书写」聚焦上方编辑器，或使用侧栏标签筛选。聚焦后可使用底部工具栏与 ⌘S / Ctrl+S 保存。
        </p>
        <button type="button" class="btn btn-primary btn-sm empty-focus-btn" @click="emit('focus-creator')">
          开始书写
        </button>
      </UiEmptyState>
      <template v-else>
        <MemoView v-for="id in idsSoFar" :key="id" :id="id" />
        <div class="footer">
          <button v-if="hasMore" type="button" class="btn btn-secondary btn-sm load-more" @click="emit('load-more')">
            加载更多
          </button>
          <span v-else class="end-of-list">— 已加载全部 —</span>
        </div>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { NotebookPen } from 'lucide-vue-next'

import MemoView from './MemoView.vue'
import UiSkeleton from '@/components/ui/UiSkeleton.vue'
import UiEmptyState from '@/components/ui/UiEmptyState.vue'

import type { MemoID } from '@/types/memo'

defineProps<{
  idsSoFar: MemoID[]
  hasMore: boolean
  isEmpty: boolean
  listLoading: boolean
}>()

const emit = defineEmits<{
  'load-more': []
  'focus-creator': []
}>()
</script>

<style scoped lang="scss">
.memo-list {
  flex: 1;
  min-height: 0;
  overflow-y: auto;

  display: flex;
  flex-direction: column;
  gap: 1.25rem;

  .list-loading {
    display: flex;
    flex-direction: column;
    gap: 0.875rem;
    padding: 0.35rem 0;
  }

  .list-sk-block {
    min-height: 4.5rem;
  }

  .empty-desc {
    font-size: var(--text-caption);
    line-height: 1.55;
    color: var(--color-text-label);
    margin-bottom: 0;
  }

  .empty-focus-btn {
    margin-top: 1rem;
  }

  .footer {
    text-align: center;
    margin: 1rem;
    margin-bottom: 3rem;

    .end-of-list {
      color: var(--color-text-label);
      font-size: var(--text-caption);
    }
  }
}
</style>
