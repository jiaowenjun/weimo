import axios from "axios";

function isRecord(value: unknown): value is Record<string, unknown> {
  return typeof value === "object" && value !== null;
}

export function toUserMessage(
  error: unknown,
  fallback = "操作失败，请稍后重试",
) {
  if (axios.isAxiosError(error)) {
    const data = error.response?.data;

    if (isRecord(data)) {
      if (typeof data.error === "string" && data.error.trim()) {
        return data.error.trim();
      }

      if (typeof data.message === "string" && data.message.trim()) {
        return data.message.trim();
      }
    }

    const status = error.response?.status;
    if (status === 401) return "未授权，请重新登录";
    if (status === 403) return "没有权限执行此操作";
    if (status === 404) return "请求的资源不存在";
    if (status === 409) return "与现有数据冲突";
    if (status === 422) return "提交的数据无效";
    if (status && status >= 500) return "服务器异常，请稍后重试";
    if (error.code === "ERR_NETWORK") return "网络不可用，请检查连接";
  }

  if (error instanceof Error && error.message) {
    return error.message;
  }

  return fallback;
}
