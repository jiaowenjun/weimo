import { devDebug } from '@/utils/devLog'

/**
 * AccessToken 管理类
 * 提供访问令牌的存储、获取和删除功能
 */
class AccessToken {
  private readonly storageKey: string
  private readonly storage: Storage

  constructor(storageKey: string = 'access_token', storage: Storage = localStorage) {
    this.storageKey = storageKey
    this.storage = storage
  }

  private parseJwtPayload(token: string): any {
    const parts = token.split('.')
    const payloadBase64 = parts[1]
    if (!payloadBase64) {
      throw new Error('Invalid JWT token')
    }
    return JSON.parse(atob(payloadBase64))
  }

  /**
   * 获取访问令牌
   * @returns 返回存储的访问令牌，如果不存在则返回 null
   */
  get(): string | null {
    devDebug('从本地获取 token', this.storageKey)
    return this.storage.getItem(this.storageKey)
  }

  /**
   * 设置访问令牌
   * @param token 要存储的访问令牌
   */
  set(token: string): void {
    if (!token) {
      console.warn('尝试设置空的 token')
      return
    }
    devDebug('保存 token 到本地', this.storageKey, token)
    this.storage.setItem(this.storageKey, token)
  }

  /**
   * 移除访问令牌
   */
  remove(): void {
    devDebug('删除本地 token', this.storageKey)
    this.storage.removeItem(this.storageKey)
  }

  /**
   * 检查令牌是否存在
   * @returns 如果令牌存在则返回 true，否则返回 false
   */
  exists(): boolean {
    const hasToken = !!this.get()
    return hasToken
  }

  /**
   * 检查令牌是否已过期（基于 JWT 格式）
   * @returns 如果令牌已过期则返回 true，如果不是 JWT 格式或未过期则返回 false
   */
  isExpired(): boolean {
    const token = this.get()
    if (!token) {
      return true
    }

    try {
      const payload = this.parseJwtPayload(token)
      const currentTime = Math.floor(Date.now() / 1000)
      const isExpired = payload.exp && payload.exp < currentTime
      return isExpired
    } catch {
      devDebug('无法解析 token 或 token 不是 JWT 格式')
      return false
    }
  }

  getExpirationTime(): number | null {
    const token = this.get()
    if (!token) return null

    try {
      const payload = this.parseJwtPayload(token)
      if (typeof payload.exp !== 'number') return null
      return payload.exp
    } catch {
      devDebug('无法解析 token 过期时间')
      return null
    }
  }
}

// 创建默认实例
const accessToken = new AccessToken()

// 导出默认实例
export { accessToken, AccessToken }
