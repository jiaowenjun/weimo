<script setup lang="ts">
import type { Component } from 'vue'

defineProps<{
  title: string
  description?: string
  icon?: Component
}>()
</script>

<template>
  <div class="ui-empty-state">
    <component :is="icon" v-if="icon" class="ui-empty-state__icon" :size="40" stroke-width="1.5" />
    <p class="ui-empty-state__title">{{ title }}</p>
    <p v-if="description" class="ui-empty-state__desc">{{ description }}</p>
    <div v-else-if="$slots.default" class="ui-empty-state__desc">
      <slot />
    </div>
  </div>
</template>
