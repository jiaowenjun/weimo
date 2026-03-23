/**
 * 校验登录回跳路径，防止开放重定向；仅允许站内 path + query + hash。
 */
export function safeRedirectPath(raw: unknown): string | null {
  if (typeof raw !== 'string' || raw.length === 0) return null
  if (!raw.startsWith('/') || raw.startsWith('//')) return null
  try {
    const base = 'http://local.invalid'
    const u = new URL(raw, base)
    if (u.origin !== base) return null
    return u.pathname + u.search + u.hash
  } catch {
    return null
  }
}
