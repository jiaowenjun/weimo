<!-- 笔记列表组件：用于展示所有笔记的列表视图 -->
<template>
  <div class="memo-list">
    <div v-if="listLoading" class="list-loading" aria-busy="true">
      <NSkeleton v-for="n in 3" :key="n" class="list-sk-block" height="4.5rem" round />
    </div>
    <template v-else>
      <NEmpty v-if="isEmpty" description="暂无笔记" size="large" class="memo-list-empty">
        <template #icon>
          <NotebookPen :size="40" stroke-width="1.5" class="memo-list-empty__icon" />
        </template>
        <template #extra>
          <p class="empty-desc">
            点击「开始书写」聚焦上方编辑器，或使用侧栏标签筛选。聚焦后可使用底部工具栏与 ⌘S / Ctrl+S 保存。
          </p>
          <NButton type="primary" size="small" class="empty-focus-btn" @click="emit('focus-creator')">
            开始书写
          </NButton>
        </template>
      </NEmpty>
      <template v-else>
        <MemoView v-for="id in idsSoFar" :key="id" :id="id" />
        <div class="footer">
          <NButton v-if="hasMore" size="small" @click="emit('load-more')">加载更多</NButton>
          <span v-else class="end-of-list">— 已加载全部 —</span>
        </div>
      </template>
    </template>
  </div>
</template>

<script setup lang="ts">
import { NotebookPen } from 'lucide-vue-next'

import MemoView from './MemoView.vue'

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

  .memo-list-empty {
    width: 100%;
    padding: 2.25rem 1.25rem;
    border: 1px dashed var(--color-border-panel);
    border-radius: var(--radius-app-xl);
    background: var(--color-bg-panel);
    box-shadow: var(--shadow-panel-sm);
  }

  .memo-list-empty__icon {
    color: var(--color-text-label);
    opacity: 0.85;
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
