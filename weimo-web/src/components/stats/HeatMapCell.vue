<template>
  <!-- 有笔记时显示带 tooltip 的 cell -->
  <Tooltip v-if="data.count > 0 || isToday">
    <div
      class="heatmap-cell show-tooltip"
      :style="{ backgroundColor: colorScale(data.count) }"
      :class="{ today: isToday }"
    ></div>

    <template #popper>{{ data.count }} 条笔记于 {{ data.date }}</template>
  </Tooltip>

  <!-- 无笔记时直接显示 cell，不带 tooltip -->
  <div v-else class="heatmap-cell" :style="{ backgroundColor: colorScale(data.count) }"></div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { Tooltip } from 'floating-vue'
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

// 热度颜色映射
const colorScale = (count: number) => {
  if (count === 0) return 'var(--color-heat0)'
  if (count === 1) return 'var(--color-heat1)'
  if (count === 2) return 'var(--color-heat2)'
  if (count === 3) return 'var(--color-heat3)'
  if (count === 4) return 'var(--color-heat4)'
  if (count === 5) return 'var(--color-heat5)'
  return 'var(--color-heat6)'
}

// 判断是否为今天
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
