import { defineStore } from 'pinia'
import { ref } from 'vue'

export type ToastVariant = 'default' | 'success' | 'error'

export type ToastItem = {
  id: number
  message: string
  variant: ToastVariant
}

const DEFAULT_DURATION_MS = 4000

export const useToastStore = defineStore('toast', () => {
  const items = ref<ToastItem[]>([])
  let seq = 0

  const dismiss = (id: number) => {
    items.value = items.value.filter((t) => t.id !== id)
  }

  const push = (message: string, variant: ToastVariant = 'default', durationMs = DEFAULT_DURATION_MS) => {
    const id = ++seq
    items.value.push({ id, message, variant })
    if (durationMs > 0) {
      window.setTimeout(() => dismiss(id), durationMs)
    }
    return id
  }

  return { items, push, dismiss }
})
