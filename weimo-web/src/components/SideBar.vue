<template>
  <div class="sidebar">
    <Suspense>
      <UserStats />
      <template #fallback>
        <div class="stats-fallback surface-card surface-card--chrome" aria-busy="true">
          <div class="stats-fallback-dash">
            <UiSkeleton variant="line" :skeleton-style="{ width: '28%' }" />
            <UiSkeleton variant="line" :skeleton-style="{ width: '28%' }" />
            <UiSkeleton variant="line" :skeleton-style="{ width: '28%' }" />
          </div>
          <UiSkeleton variant="block" :skeleton-style="{ minHeight: '5.5rem' }" />
        </div>
      </template>
    </Suspense>
    <TagTree />
  </div>
</template>

<script setup lang="ts">
import { defineAsyncComponent } from 'vue'
import TagTree from '@/components/tagtree/TagTree.vue'
import UiSkeleton from '@/components/ui/UiSkeleton.vue'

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
