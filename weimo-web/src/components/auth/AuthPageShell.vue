<script setup lang="ts">
defineProps<{
  title: string
  subtitle?: string
}>()
</script>

<template>
  <div class="auth-shell">
    <div class="surface-card auth-card">
      <h1 class="auth-title">{{ title }}</h1>
      <p v-if="subtitle" class="auth-subtitle">{{ subtitle }}</p>
      <div class="auth-body">
        <slot />
      </div>
    </div>
  </div>
</template>

<style scoped lang="scss">
.auth-shell {
  min-height: 100%;
  display: flex;
  align-items: flex-start;
  justify-content: center;
  padding: 2.25rem 1rem;
}

.auth-card {
  width: min(100%, 24rem);
  padding: 1.65rem 1.5rem;
  box-shadow: var(--shadow-panel-md);
}

.auth-title {
  font-size: var(--text-page-title);
  font-weight: 600;
  letter-spacing: -0.02em;
  margin-bottom: 0.3rem;
  line-height: 1.25;
  color: var(--color-text);
}

.auth-subtitle {
  font-size: var(--text-caption);
  color: var(--color-text-label);
  margin-bottom: 1rem;
  line-height: 1.45;
}

.auth-body {
  display: flex;
  flex-direction: column;
  gap: 0.75rem;
}
</style>
