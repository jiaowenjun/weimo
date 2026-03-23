<template>
  <div class="dash-item">
    <div class="value">
      {{ value }}
    </div>
    <div class="unit">
      {{ unit }}
    </div>
  </div>
</template>

<script setup lang="ts">
defineProps<{
  // 统计数据
  value: string | number
  // 单位
  unit: string
}>()
</script>

<style scoped lang="scss">
.dash-item {
  display: flex;
  flex-direction: column;
  justify-content: center;

  .value {
    font-weight: bold;
    font-size: 1.5rem;
    color: var(--color-text-title);
    font-variant-numeric: tabular-nums;
  }

  .unit {
    font-size: var(--text-caption);
    color: var(--color-text-label);
  }
}
</style>
