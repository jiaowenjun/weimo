<script setup lang="ts">
import { computed } from 'vue'
import useTreeStore from '@/stores/tree'

const treeStore = useTreeStore()
const isSelected = computed(() => treeStore.selectedTag === '')
</script>

<template>
  <div class="head" :class="{ 'is-selected': isSelected }">
    <span class="icon">#</span>
    <span class="label" @click="treeStore.setSelectedTag('')">全部标签</span>
  </div>
</template>

<style scoped lang="scss">
// 图标宽度
$icon-size: 1rem;

.head {
  border-radius: var(--radius-app-sm);
  display: flex;
  align-items: center;
  transition: background-color var(--duration-app) var(--ease-app);

  &:hover {
    background-color: var(--color-bg-tag-hover);
  }

  &.is-selected {
    background-color: var(--color-bg-tag-selected);
  }

  // 左侧图标
  .icon {
    // 图标宽度
    flex: 0 0 $icon-size;
    text-align: center;
  }

  // 中间标签
  .label {
    flex: 1;
    cursor: pointer;

    text-wrap: nowrap;
    text-overflow: ellipsis;
  }
}
</style>
