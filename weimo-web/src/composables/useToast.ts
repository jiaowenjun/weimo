import { useToastStore, type ToastVariant } from '@/stores/toast'

export default function useToast() {
  const store = useToastStore()

  return {
    show: (message: string, variant: ToastVariant = 'default') => store.push(message, variant),
    success: (message: string) => store.push(message, 'success'),
    error: (message: string) => store.push(message, 'error'),
  }
}
