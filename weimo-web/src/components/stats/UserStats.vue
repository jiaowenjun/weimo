<template>
  <div class="stats">
    <div class="stats-wrapper">
      <StatsDash v-if="stats" :stats="stats" />
      <HeatMap v-if="stats" :data="stats.daily_note_count" />
      <div v-if="isLoading" class="loading">加载中...</div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { onMounted, ref, watch } from 'vue'

import StatsDash from './StatsDash.vue'
import HeatMap from './HeatMap.vue'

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
  background-color: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel);
  border-radius: 1rem;

  padding-top: 0.5rem;
  padding-bottom: 0.5rem;

  display: flex;
  align-items: center;
  justify-content: center;

  .stats-wrapper {
    display: flex;
    flex-direction: column;
    gap: 1rem;
  }
}
</style>
