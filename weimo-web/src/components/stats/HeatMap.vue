<template>
  <div class="heatmap">
    <div class="heatmap-grid">
      <HeatMapCell v-for="(day, idx) in all_days" :key="idx" :data="day" />
    </div>
    <div class="heatmap-month-labels">
      <div
        v-for="label in month_labels"
        :key="label.name"
        :style="getLabelStyle(label.col_idx)"
        class="heatmap-month-label"
      >
        {{ label.name }}
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'

import dayjs from 'dayjs'
import isoWeek from 'dayjs/plugin/isoWeek'
import isSameOrBefore from 'dayjs/plugin/isSameOrBefore'

import HeatMapCell, { type CellData } from './HeatMapCell.vue'
import type { DailyNoteCount } from '@/types/stats'

// 支持周起始为周一
dayjs.extend(isoWeek)
// 支持 isSameOrBefore
dayjs.extend(isSameOrBefore)

// 月标签接口
interface MonthLabel {
  name: string
  col_idx: number
}

const props = defineProps({
  // 开始日期，格式：YYYY-MM-DD
  sd: {
    type: String,
    // 默认显示最近 84 天（12 周）
    default: () => dayjs().subtract(84, 'day').format('YYYY-MM-DD'),
  },
  // 结束日期，格式：YYYY-MM-DD
  ed: {
    type: String,
    // 默认截止到今天
    default: () => dayjs().format('YYYY-MM-DD'),
  },
  // 热度数据
  data: {
    type: Array as () => DailyNoteCount,
    required: true,
  },
})

// 生成所有天的数据数组
const all_days = computed(() => {
  const startDate = dayjs(props.sd).startOf('isoWeek')
  const endDate = dayjs(props.ed).endOf('isoWeek')

  // 日期 -> 笔记数（只记录有笔记的日期）
  const dataMap = new Map<number, number>(props.data)
  // 每个日期的数据（包括没有笔记的日期）
  const days: CellData[] = []

  // 遍历日期
  let currentDate = startDate
  while (currentDate.isSameOrBefore(endDate, 'day')) {
    const dateStr = currentDate.format('YYYY-MM-DD')
    const dateInt = Number(currentDate.format('YYYYMMDD'))

    days.push({
      date: dateStr,
      count: dataMap.get(dateInt) ?? 0,
    })

    currentDate = currentDate.add(1, 'day')
  }

  return days
})

// 月份标签: 找到包含月首的列
const month_labels = computed(() => {
  // 将数据按周分组，每7天为一列
  const week_cols: CellData[][] = []
  for (let i = 0; i < all_days.value.length; i += 7) {
    week_cols.push(all_days.value.slice(i, i + 7))
  }

  // 遍历每列，找出包含月首的列
  return week_cols
    .map((col, col_idx) => {
      const monthStart = col.find((day) => dayjs(day.date).date() === 1)
      return monthStart
        ? {
            name: dayjs(monthStart.date).format('M月'),
            col_idx,
          }
        : null
    })
    .filter(Boolean) as MonthLabel[]
})

// 常量定义
const CELL_WIDTH = 12
const CELL_GAP = 4

// 计算月份标签位置
const getLabelStyle = (col_idx: number) => ({
  left: `${col_idx * (CELL_WIDTH + CELL_GAP) - 2}px`,
})
</script>

<style scoped lang="scss">
.heatmap {
  display: flex;
  flex-direction: column;
  gap: 4px;

  .heatmap-grid {
    display: grid;
    // 7 行，行高 12px，行列间距 4px
    grid-template-rows: repeat(7, 12px);
    gap: 4px;
    // 列优先布局
    grid-auto-flow: column;
  }

  .heatmap-month-labels {
    height: 16px;
    position: relative;
    font-size: 12px;
    color: var(--color-text-label);

    .heatmap-month-label {
      position: absolute;
      top: 0;
      white-space: nowrap;
    }
  }
}
</style>
