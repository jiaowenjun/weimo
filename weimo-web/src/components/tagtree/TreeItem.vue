<template>
  <div class="item" :class="{ 'is-selected': isSelected }">
    <button class="icon" :class="{ 'has-children': hasChildren }" @click="emit('clickIcon')">
      {{ hasChildren ? (isExpanded ? '-' : '+') : '#' }}
    </button>
    <button class="label" @click="emit('clickLabel')">{{ label }}</button>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import type { TagTree } from '@/types/tag'

const props = defineProps<{
  node: TagTree
  isSelected: boolean
  isExpanded: boolean
}>()

const hasChildren = props.node.children.length > 0

const emit = defineEmits<{
  (e: 'clickIcon'): void
  (e: 'clickLabel'): void
}>()

// node label = node tag split by '/' and get the last part
const label = computed(() => {
  const parts = props.node.tag.split('/')
  return parts[parts.length - 1]
})
</script>

<style scoped lang="scss">
// 图标宽度
$icon-size: 1rem;

button {
  border: none;
  background: none;
  margin: 0;
  padding: 0;
  font: inherit;
  color: inherit;
}

.item {
  display: flex;
  align-items: center;
  border-radius: var(--radius-app-sm);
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
  }

  // 有子节点图标
  .icon.has-children {
    cursor: pointer;
  }

  // 中间标签
  .label {
    flex: 1;

    text-align: left;
    text-wrap: nowrap;
    text-overflow: ellipsis;

    cursor: pointer;
  }
}
</style>
