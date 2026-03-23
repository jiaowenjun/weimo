import { useMessage } from 'naive-ui'

export type ToastVariant = 'default' | 'success' | 'error'

export default function useToast() {
  const message = useMessage()

  return {
    show: (msg: string, variant: ToastVariant = 'default') => {
      if (variant === 'success') message.success(msg)
      else if (variant === 'error') message.error(msg)
      else message.info(msg)
    },
    success: (msg: string) => message.success(msg),
    error: (msg: string) => message.error(msg),
  }
}
