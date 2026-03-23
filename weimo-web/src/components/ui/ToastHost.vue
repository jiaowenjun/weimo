<script setup lang="ts">
import { storeToRefs } from 'pinia'
import { useToastStore } from '@/stores/toast'

const store = useToastStore()
const { items } = storeToRefs(store)
</script>

<template>
  <Teleport to="body">
    <div class="toast-host" aria-live="polite" aria-relevant="additions">
      <TransitionGroup name="toast" tag="div" class="toast-stack">
        <div
          v-for="t in items"
          :key="t.id"
          class="toast-item"
          :class="{
            'toast-item--success': t.variant === 'success',
            'toast-item--error': t.variant === 'error',
          }"
          role="status"
        >
          {{ t.message }}
        </div>
      </TransitionGroup>
    </div>
  </Teleport>
</template>

<style scoped lang="scss">
.toast-host {
  position: fixed;
  bottom: 1.25rem;
  left: 50%;
  transform: translateX(-50%);
  z-index: 9999;
  pointer-events: none;
  width: min(100% - 2rem, 24rem);
}

.toast-stack {
  display: flex;
  flex-direction: column;
  gap: 0.5rem;
  align-items: stretch;
}

.toast-item {
  pointer-events: auto;
  padding: 0.65rem 1rem;
  border-radius: 0.75rem;
  font-size: 0.9rem;
  line-height: 1.4;
  color: var(--color-text);
  background: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel);
  box-shadow: 0 4px 24px rgba(0, 0, 0, 0.12);
}

.toast-item--success {
  border-color: var(--theme45);
}

.toast-item--error {
  border-color: hsl(0 70% 45%);
}

.toast-enter-active,
.toast-leave-active {
  transition:
    opacity var(--duration-app) var(--ease-app),
    transform var(--duration-app) var(--ease-app);
}

.toast-enter-from,
.toast-leave-to {
  opacity: 0;
  transform: translateY(0.5rem);
}
</style>
