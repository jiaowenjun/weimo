<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'

import TreeNode from './TreeNode.vue'
import TreeHead from './TreeHead.vue'

import useTagTree from '@/composables/useTag'
import useTreeStore from '@/stores/tree'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useMemoDeleteEventStore from '@/stores/deleteEvent'

import type { TagTree as TagTreeType } from '@/types/tag'
import { devDebug } from '@/utils/devLog'

const { getTagTree, isLoading } = useTagTree()

const tagTree = ref<TagTreeType | null>(null)
const treeStore = useTreeStore()

const refreshInfo = async () => {
  devDebug(`[TagTree] 刷新标签树...`)
  tagTree.value = await getTagTree()
  treeStore.setTagTree(tagTree.value)
}

onMounted(async () => {
  await refreshInfo()
})

const memoCreateEventStore = useMemoCreateEventStore()
const memoDeleteEventStore = useMemoDeleteEventStore()

watch([() => memoCreateEventStore.event, () => memoDeleteEventStore.event], async () => {
  await refreshInfo()
})
</script>

<template>
  <div class="tag-tree">
    <TreeHead />
    <div class="nodes">
      <TreeNode v-for="node in tagTree?.children" :key="node.tag" :node="node" />
    </div>
    <div v-if="isLoading" class="loading">加载中...</div>
  </div>
</template>

<style scoped lang="scss">
.tag-tree {
  border: 1px solid var(--color-border-panel);
  border-radius: 1rem;

  background-color: var(--color-bg-panel);

  padding: 0.5rem 1rem;

  overflow-y: auto;
}
</style>
