<template>
  <div class="sidebar">
    <UserStats />
    <TagTree />
  </div>
</template>

<script setup lang="ts">
import UserStats from '@/components/stats/UserStats.vue'
import TagTree from '@/components/tagtree/TagTree.vue'
</script>

<style scoped>
.sidebar {
  grid-area: sidebar;

  /* 不要让 SideBar 的高度被内容撑开 */
  overflow-y: hidden;

  display: grid;
  gap: 1rem;
  grid-template-rows: auto minmax(0, 1fr);
}
</style>
