<script setup lang="ts">
import { watch, onMounted, onBeforeUnmount, ref, nextTick } from 'vue'

const props = defineProps<{
  modelValue: boolean
  title?: string
  message: string
  confirmLabel?: string
  cancelLabel?: string
}>()

const emit = defineEmits<{
  'update:modelValue': [value: boolean]
  confirm: []
}>()

const panelRef = ref<HTMLElement | null>(null)

const close = () => {
  emit('update:modelValue', false)
}

const confirm = () => {
  emit('confirm')
  close()
}

const onKeydown = (e: KeyboardEvent) => {
  if (e.key === 'Escape') close()
}

watch(
  () => props.modelValue,
  async (open) => {
    if (open) {
      document.body.style.overflow = 'hidden'
      await nextTick()
      panelRef.value?.querySelector<HTMLButtonElement>('[data-autofocus]')?.focus()
    } else {
      document.body.style.overflow = ''
    }
  },
)

onMounted(() => {
  window.addEventListener('keydown', onKeydown)
})

onBeforeUnmount(() => {
  window.removeEventListener('keydown', onKeydown)
  document.body.style.overflow = ''
})
</script>

<template>
  <Teleport to="body">
    <div
      v-if="modelValue"
      class="cd-overlay"
      role="presentation"
      @click.self="close"
    >
      <div
        ref="panelRef"
        class="cd-panel surface-card"
        role="alertdialog"
        aria-modal="true"
        :aria-labelledby="title ? 'cd-title' : undefined"
        @click.stop
      >
        <h2 v-if="title" id="cd-title" class="cd-title">{{ title }}</h2>
        <p class="cd-message">{{ message }}</p>
        <div class="cd-actions">
          <button type="button" class="btn btn-ghost btn-sm" data-autofocus @click="close">
            {{ cancelLabel ?? '取消' }}
          </button>
          <button type="button" class="btn btn-danger btn-sm" @click="confirm">
            {{ confirmLabel ?? '确定' }}
          </button>
        </div>
      </div>
    </div>
  </Teleport>
</template>

<style scoped lang="scss">
.cd-overlay {
  position: fixed;
  inset: 0;
  z-index: 9000;
  background: rgba(0, 0, 0, 0.35);
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 1rem;
  animation: cd-fade-in var(--duration-app-slow) var(--ease-app);
}

.cd-panel {
  width: min(100%, 22rem);
  padding: 1.35rem 1.25rem;
  border-radius: var(--radius-app-xl);
  box-shadow: var(--shadow-panel-md);
}

.cd-title {
  font-size: 1.05rem;
  margin-bottom: 0.5rem;
  font-weight: 600;
  color: var(--color-text);
}

.cd-message {
  font-size: 0.9rem;
  line-height: 1.55;
  color: var(--color-text-label);
  margin-bottom: 1.25rem;
}

.cd-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
  flex-wrap: wrap;
}

@keyframes cd-fade-in {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@media (prefers-reduced-motion: reduce) {
  .cd-overlay {
    animation: none;
  }
}
</style>
