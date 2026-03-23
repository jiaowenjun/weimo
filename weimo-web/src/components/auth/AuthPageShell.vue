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
  padding: 2.5rem 1rem;
}

.auth-card {
  width: min(100%, 24rem);
  padding: 2rem 1.75rem;
  box-shadow: var(--shadow-panel-md);
}

.auth-title {
  font-size: 1.35rem;
  font-weight: 600;
  letter-spacing: -0.02em;
  margin-bottom: 0.35rem;
  color: var(--color-text);
}

.auth-subtitle {
  font-size: 0.875rem;
  color: var(--color-text-label);
  margin-bottom: 1.35rem;
  line-height: 1.5;
}

.auth-body {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
</style>
