<template>
  <div class="sidebar">
    <Suspense>
      <UserStats />
      <template #fallback>
        <div class="stats-fallback surface-card surface-card--chrome" aria-busy="true">
          <div class="stats-fallback-dash">
            <NSkeleton height="0.875rem" width="28%" round />
            <NSkeleton height="0.875rem" width="28%" round />
            <NSkeleton height="0.875rem" width="28%" round />
          </div>
          <NSkeleton height="5.5rem" round class="stats-fallback-heat" />
        </div>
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
  gap: 1.25rem;
  grid-template-rows: auto minmax(0, 1fr);
}

.stats-fallback {
  padding: 0.85rem 1rem;
  display: flex;
  flex-direction: column;
  gap: 1rem;
}

.stats-fallback-dash {
  display: flex;
  justify-content: space-between;
  gap: 0.75rem;
}
</style>
