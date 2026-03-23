import axios from 'axios'

type ErrorBody = { error?: string }

function isRecord(v: unknown): v is Record<string, unknown> {
  return typeof v === 'object' && v !== null
}

/**
 * 将网络或未知错误转为简短中文提示（供 Toast / 表单展示）。
 */
export function toUserMessage(err: unknown, fallback = '操作失败，请稍后重试'): string {
  if (axios.isAxiosError(err)) {
    const data = err.response?.data
    if (isRecord(data) && typeof data.error === 'string' && data.error.trim()) {
      return data.error.trim()
    }
    const status = err.response?.status
    if (status === 401) return '未授权，请重新登录'
    if (status === 403) return '没有权限执行此操作'
    if (status === 404) return '请求的资源不存在'
    if (status === 409) return '与现有数据冲突'
    if (status === 422) return '提交的数据无效'
    if (status && status >= 500) return '服务器异常，请稍后重试'
    if (err.code === 'ERR_NETWORK') return '网络不可用，请检查连接'
  }
  if (err instanceof Error && err.message) {
    return err.message
  }
  return fallback
}
