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
        class="cd-panel"
        role="alertdialog"
        aria-modal="true"
        :aria-labelledby="title ? 'cd-title' : undefined"
        @click.stop
      >
        <h2 v-if="title" id="cd-title" class="cd-title">{{ title }}</h2>
        <p class="cd-message">{{ message }}</p>
        <div class="cd-actions">
          <button type="button" class="cd-btn cd-btn--ghost" data-autofocus @click="close">
            {{ cancelLabel ?? '取消' }}
          </button>
          <button type="button" class="cd-btn cd-btn--danger" @click="confirm">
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
  animation: cd-fade-in 0.2s ease;
}

.cd-panel {
  width: min(100%, 22rem);
  padding: 1.25rem;
  border-radius: 1rem;
  background: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel);
  box-shadow: 0 12px 40px rgba(0, 0, 0, 0.15);
}

.cd-title {
  font-size: 1.05rem;
  margin-bottom: 0.5rem;
  font-weight: 600;
  color: var(--color-text);
}

.cd-message {
  font-size: 0.9rem;
  line-height: 1.5;
  color: var(--color-text-label);
  margin-bottom: 1.25rem;
}

.cd-actions {
  display: flex;
  justify-content: flex-end;
  gap: 0.5rem;
}

.cd-btn {
  cursor: pointer;
  padding: 0.45rem 0.9rem;
  border-radius: 0.5rem;
  font-size: 0.9rem;
  border: 1px solid transparent;
  transition:
    background-color 0.15s ease,
    border-color 0.15s ease;
}

.cd-btn--ghost {
  background: transparent;
  color: var(--color-text);
  border-color: var(--color-border-panel);

  &:hover {
    background: var(--color-bg-menu-hover);
  }
}

.cd-btn--danger {
  background: hsl(0 55% 42%);
  color: hsl(0 0% 98%);

  &:hover {
    filter: brightness(1.08);
  }
}

@keyframes cd-fade-in {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}
</style>
