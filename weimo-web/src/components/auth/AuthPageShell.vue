<script setup lang="ts">
defineProps<{
  title: string
  subtitle?: string
}>()
</script>

<template>
  <div class="auth-shell">
    <div class="auth-card">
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
  padding: 2rem 1rem;
}

.auth-card {
  width: min(100%, 22rem);
  padding: 1.75rem;
  border-radius: 1rem;
  background: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel);
  box-shadow: 0 8px 32px rgba(0, 0, 0, 0.06);
}

.auth-title {
  font-size: 1.35rem;
  font-weight: 600;
  margin-bottom: 0.35rem;
  color: var(--color-text);
}

.auth-subtitle {
  font-size: 0.875rem;
  color: var(--color-text-label);
  margin-bottom: 1.25rem;
  line-height: 1.45;
}

.auth-body {
  display: flex;
  flex-direction: column;
  gap: 1rem;
}
</style>
