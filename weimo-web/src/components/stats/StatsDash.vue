<script setup lang="ts">
import { computed } from 'vue'
import type { Stats } from '@/types/stats'
import StatsDashItem from './StatsDashItem.vue'

const props = defineProps<{
  stats: Stats
}>()

// 字数单位
const wordCountUnit = computed(() => {
  if (props.stats.word_count < 1000) {
    return '字'
  } else if (props.stats.word_count < 10000) {
    return '千字'
  } else {
    return '万字'
  }
})

// 字数显示值
const wordCountByUnit = computed(() => {
  if (props.stats.word_count < 1000) {
    return props.stats.word_count
  } else if (props.stats.word_count < 10000) {
    return (props.stats.word_count / 1000).toFixed(1)
  } else {
    return (props.stats.word_count / 10000).toFixed(1)
  }
})
</script>

<template>
  <div class="stats-dash">
    <StatsDashItem :value="stats.note_count" unit="笔记" />
    <StatsDashItem :value="stats.daily_note_count.length" unit="天" />
    <StatsDashItem :value="wordCountByUnit" :unit="wordCountUnit" />
  </div>
</template>

<style scoped>
.stats-dash {
  display: flex;
  justify-content: space-between;
}
</style>
