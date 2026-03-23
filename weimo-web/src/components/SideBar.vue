<template>
  <div class="sidebar">
    <Suspense>
      <UserStats />
      <template #fallback>
        <div class="lazy-fallback" aria-busy="true">统计加载中…</div>
      </template>
    </Suspense>
    <TagTree />
  </div>
</template>

<script setup lang="ts">
import { defineAsyncComponent } from 'vue'
import TagTree from '@/components/tagtree/TagTree.vue'

const UserStats = defineAsyncComponent(() => import('@/components/stats/UserStats.vue'))
</script>

<style scoped>
.sidebar {
  height: 100%;
  min-height: 0;
  overflow-y: hidden;

  display: grid;
  gap: 1rem;
  grid-template-rows: auto minmax(0, 1fr);
}

.lazy-fallback {
  font-size: 0.85rem;
  color: var(--color-text-label);
  padding: 0.5rem 0;
}
</style>
