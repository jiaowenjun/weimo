<script setup lang="ts">
import { computed } from 'vue'
import UiSkeleton from '@/components/ui/UiSkeleton.vue'

const props = defineProps<{
  title: string
  totalCount: number
  visibleCount: number
  hasMore: boolean
  loading: boolean
}>()

const caption = computed(() => {
  if (props.loading) return ''
  if (props.totalCount === 0) return '暂无笔记'
  if (props.hasMore) return `已显示 ${props.visibleCount} / ${props.totalCount} 条`
  return `共 ${props.totalCount} 条`
})
</script>

<template>
  <header class="page-header">
    <div class="page-header__titles">
      <h1 class="page-header__title">{{ title }}</h1>
      <template v-if="loading">
        <div class="page-header__caption-skel" aria-hidden="true">
          <UiSkeleton variant="line" class="page-header__sk" :skeleton-style="{ width: '9rem' }" />
        </div>
      </template>
      <p v-else class="page-header__caption">{{ caption }}</p>
    </div>
  </header>
</template>

<style scoped lang="scss">
.page-header {
  flex-shrink: 0;
}

.page-header__titles {
  min-width: 0;
}

.page-header__title {
  font-size: var(--text-page-title);
  font-weight: 600;
  letter-spacing: -0.02em;
  color: var(--color-text-title);
  line-height: 1.25;
  margin-bottom: 0.2rem;
}

.page-header__caption {
  font-size: var(--text-caption);
  line-height: 1.4;
  color: var(--color-text-label);
}

.page-header__caption-skel {
  padding: 0.15rem 0;
}

.page-header__sk {
  border-radius: var(--radius-app-sm);
  max-width: 12rem;
}
</style>
