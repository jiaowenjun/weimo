<template>
  <div class="stats surface-card surface-card--chrome">
    <div class="stats-wrapper">
      <template v-if="isLoading">
        <div class="stats-skeleton-dash">
          <UiSkeleton variant="line" :skeleton-style="{ width: '28%' }" />
          <UiSkeleton variant="line" :skeleton-style="{ width: '28%' }" />
          <UiSkeleton variant="line" :skeleton-style="{ width: '28%' }" />
        </div>
        <UiSkeleton variant="block" class="stats-skeleton-heat" :skeleton-style="{ minHeight: '5.5rem' }" />
      </template>
      <template v-else>
        <StatsDash v-if="stats" :stats="stats" />
        <HeatMap v-if="stats" :data="stats.daily_note_count" />
      </template>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'

import StatsDash from './StatsDash.vue'
import HeatMap from './HeatMap.vue'
import UiSkeleton from '@/components/ui/UiSkeleton.vue'

import useStats from '@/composables/useStats'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useMemoDeleteEventStore from '@/stores/deleteEvent'

import type { Stats } from '@/types/stats'
import { devDebug } from '@/utils/devLog'

const { getStats, isLoading } = useStats()

const stats = ref<Stats | null>(null)

const refreshInfo = async () => {
  devDebug(`[UserStats] 刷新用户统计信息...`)
  stats.value = await getStats()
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

<style scoped lang="scss">
.stats {
  padding: 0.85rem 1rem;

  display: flex;
  align-items: center;
  justify-content: center;

  .stats-wrapper {
    display: flex;
    flex-direction: column;
    gap: 1rem;
    width: 100%;
  }
}

.stats-skeleton-dash {
  display: flex;
  justify-content: space-between;
  gap: 0.75rem;
  width: 100%;
}

.stats-skeleton-heat {
  width: 100%;
}
</style>
