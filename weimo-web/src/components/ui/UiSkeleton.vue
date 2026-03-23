<script setup lang="ts">
withDefaults(
  defineProps<{
    variant?: 'line' | 'block' | 'circle'
    /** 覆盖高度等，如 `{ minHeight: '120px' }` */
    skeletonStyle?: string | Record<string, string>
  }>(),
  {
    variant: 'line',
    skeletonStyle: undefined,
  },
)
</script>

<template>
  <div
    class="ui-skeleton"
    :class="{
      'ui-skeleton--line': variant === 'line',
      'ui-skeleton--block': variant === 'block',
      'ui-skeleton--circle': variant === 'circle',
    }"
    :style="skeletonStyle"
    role="presentation"
    aria-hidden="true"
  />
</template>
