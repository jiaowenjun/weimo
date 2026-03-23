<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'

import TreeNode from './TreeNode.vue'
import TreeHead from './TreeHead.vue'
import UiSkeleton from '@/components/ui/UiSkeleton.vue'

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
  <div class="tag-tree surface-card surface-card--chrome">
    <TreeHead />
    <div v-if="isLoading" class="tag-tree-skeleton" aria-busy="true">
      <UiSkeleton v-for="n in 6" :key="n" variant="line" class="sk-row" />
    </div>
    <div v-else class="nodes">
      <TreeNode v-for="node in tagTree?.children" :key="node.tag" :node="node" />
    </div>
  </div>
</template>

<style scoped lang="scss">
.tag-tree {
  padding: 0.65rem 1rem;
  overflow-y: auto;
}

.tag-tree-skeleton {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  padding: 0.25rem 0;
}

.sk-row {
  border-radius: var(--radius-app-sm);
}

.nodes {
  min-height: 0;
}
</style>
