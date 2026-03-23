<template>
  <NTooltip v-if="data.count > 0 || isToday" trigger="hover" placement="top">
    <template #trigger>
      <div
        class="heatmap-cell show-tooltip"
        :style="{ backgroundColor: colorScale(data.count) }"
        :class="{ today: isToday }"
      ></div>
    </template>
    {{ data.count }} 条笔记于 {{ data.date }}
  </NTooltip>

  <div
    v-else
    class="heatmap-cell"
    :style="{ backgroundColor: colorScale(data.count) }"
  ></div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import dayjs from 'dayjs'

export interface CellData {
  date: string
  count: number
}

const props = defineProps({
  data: {
    type: Object as () => CellData,
    required: true,
  },
})

const colorScale = (count: number) => {
  if (count === 0) return 'var(--color-heat0)'
  if (count === 1) return 'var(--color-heat1)'
  if (count === 2) return 'var(--color-heat2)'
  if (count === 3) return 'var(--color-heat3)'
  if (count === 4) return 'var(--color-heat4)'
  if (count === 5) return 'var(--color-heat5)'
  return 'var(--color-heat6)'
}

const isToday = computed(() => {
  return dayjs(props.data.date).isSame(dayjs(), 'day')
})
</script>

<style scoped lang="scss">
.heatmap-cell {
  width: 12px;
  height: 12px;
  border-radius: 2px;

  &.show-tooltip {
    cursor: pointer;
  }

  &.today {
    border: 1px solid var(--theme50);
  }
}
</style>
