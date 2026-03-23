import { describe, it, expect, beforeEach, vi } from 'vitest'
import { AccessToken } from '../token'

// 自定义 Storage 实现
class MockStorage implements Storage {
  private store: Record<string, string> = {}

  get length(): number {
    return Object.keys(this.store).length
  }

  clear(): void {
    this.store = {}
  }

  getItem(key: string): string | null {
    return this.store[key] ?? null
  }

  key(index: number): string | null {
    const keys = Object.keys(this.store)
    return keys[index] ?? null
  }

  removeItem(key: string): void {
    delete this.store[key]
  }

  setItem(key: string, value: string): void {
    this.store[key] = value
  }
}

describe('AccessToken', () => {
  let mockStorage: MockStorage
  let tokenManager: AccessToken

  // 创建一个有效的 JWT token（用于测试）
  const createJwtToken = (exp?: number) => {
    const header = btoa(JSON.stringify({ alg: 'HS256', typ: 'JWT' }))
    const payload = btoa(
      JSON.stringify({
        sub: 'test-user',
        exp: exp || Math.floor(Date.now() / 1000) + 3600, // 默认1小时后过期
      }),
    )
    const signature = 'test-signature'
    return `${header}.${payload}.${signature}`
  }

  const createExpiredJwtToken = () => {
    const expiredTime = Math.floor(Date.now() / 1000) - 3600 // 1小时前过期
    return createJwtToken(expiredTime)
  }

  beforeEach(() => {
    mockStorage = new MockStorage()
    tokenManager = new AccessToken('test_key', mockStorage)
    vi.clearAllMocks()
  })

  describe('constructor', () => {
    it('应该在未提供参数时使用默认参数', () => {
      const defaultToken = new AccessToken()
      expect(defaultToken).toBeInstanceOf(AccessToken)
    })

    it('应该使用自定义的 storageKey 和 storage', () => {
      const customStorage = new MockStorage()
      const customToken = new AccessToken('custom_key', customStorage)

      customToken.set('test-token')
      expect(customStorage.getItem('custom_key')).toBe('test-token')
    })

    it('应该能与 localStorage 一起工作', () => {
      const localStorageToken = new AccessToken('test_key', localStorage)
      expect(localStorageToken).toBeInstanceOf(AccessToken)
    })

    it('应该能与 sessionStorage 一起工作', () => {
      const sessionStorageToken = new AccessToken('test_key', sessionStorage)
      expect(sessionStorageToken).toBeInstanceOf(AccessToken)
    })
  })

  describe('set', () => {
    it('应该将 token 存储到 storage 中', () => {
      const token = 'test-access-token'
      tokenManager.set(token)

      expect(mockStorage.getItem('test_key')).toBe(token)
    })

    it('不应该存储空的 token', () => {
      const consoleSpy = vi.spyOn(console, 'warn').mockImplementation(() => {})

      tokenManager.set('')

      expect(mockStorage.getItem('test_key')).toBeNull()
      expect(consoleSpy).toHaveBeenCalledWith('尝试设置空的 token')

      consoleSpy.mockRestore()
    })

    it('设置 token 时应该记录调试信息', () => {
      const consoleSpy = vi.spyOn(console, 'debug').mockImplementation(() => {})
      const token = 'test-token'

      tokenManager.set(token)

      expect(consoleSpy).toHaveBeenCalledWith('保存 token 到本地', 'test_key', token)
      consoleSpy.mockRestore()
    })
  })

  describe('get', () => {
    it('应该返回已存储的 token', () => {
      const token = 'test-access-token'
      mockStorage.setItem('test_key', token)

      expect(tokenManager.get()).toBe(token)
    })

    it('当没有存储 token 时应该返回 null', () => {
      expect(tokenManager.get()).toBeNull()
    })

    it('获取 token 时应该记录调试信息', () => {
      const consoleSpy = vi.spyOn(console, 'debug').mockImplementation(() => {})

      tokenManager.get()

      expect(consoleSpy).toHaveBeenCalledWith('从本地获取 token', 'test_key')
      consoleSpy.mockRestore()
    })
  })

  describe('remove', () => {
    it('应该从 storage 中移除 token', () => {
      const token = 'test-access-token'
      mockStorage.setItem('test_key', token)

      tokenManager.remove()

      expect(mockStorage.getItem('test_key')).toBeNull()
    })

    it('移除 token 时应该记录调试信息', () => {
      const consoleSpy = vi.spyOn(console, 'debug').mockImplementation(() => {})

      tokenManager.remove()

      expect(consoleSpy).toHaveBeenCalledWith('删除本地 token', 'test_key')
      consoleSpy.mockRestore()
    })
  })

  describe('exists', () => {
    it('当 token 存在且不为空时应该返回 true', () => {
      mockStorage.setItem('test_key', 'test-token')

      expect(tokenManager.exists()).toBe(true)
    })

    it('当 token 为 null 时应该返回 false', () => {
      expect(tokenManager.exists()).toBe(false)
    })

    it('当 token 为空字符串时应该返回 false', () => {
      mockStorage.setItem('test_key', '')

      expect(tokenManager.exists()).toBe(false)
    })
  })

  describe('isExpired', () => {
    it('当没有 token 存在时应该返回 true', () => {
      expect(tokenManager.isExpired()).toBe(true)
    })

    it('对于有效的 JWT token 应该返回 false', () => {
      const validToken = createJwtToken()
      mockStorage.setItem('test_key', validToken)

      expect(tokenManager.isExpired()).toBe(false)
    })

    it('对于过期的 JWT token 应该返回 true', () => {
      const expiredToken = createExpiredJwtToken()
      mockStorage.setItem('test_key', expiredToken)

      expect(tokenManager.isExpired()).toBe(true)
    })

    it('对于非 JWT token 应该返回 false', () => {
      const consoleSpy = vi.spyOn(console, 'debug').mockImplementation(() => {})
      mockStorage.setItem('test_key', 'not-a-jwt-token')

      expect(tokenManager.isExpired()).toBe(false)
      expect(consoleSpy).toHaveBeenCalledWith('无法解析 token 或 token 不是 JWT 格式')

      consoleSpy.mockRestore()
    })

    it('对于没有 exp 声明的 JWT token 应该返回 falsy 值', () => {
      const header = btoa(JSON.stringify({ alg: 'HS256', typ: 'JWT' }))
      const payload = btoa(JSON.stringify({ sub: 'test-user' })) // no exp claim
      const signature = 'test-signature'
      const tokenWithoutExp = `${header}.${payload}.${signature}`

      mockStorage.setItem('test_key', tokenWithoutExp)

      // 当没有 exp 字段时，payload.exp && payload.exp < currentTime 返回 undefined
      // 这是一个 falsy 值，表示 token 未过期
      const result = tokenManager.isExpired()
      expect(result).toBeFalsy()
    })
  })

  describe('getExpirationTime', () => {
    it('当没有 token 存在时应该返回 null', () => {
      expect(tokenManager.getExpirationTime()).toBeNull()
    })

    it('对于有效的 JWT token 应该返回过期时间', () => {
      const expTime = Math.floor(Date.now() / 1000) + 3600
      const validToken = createJwtToken(expTime)
      mockStorage.setItem('test_key', validToken)

      expect(tokenManager.getExpirationTime()).toBe(expTime)
    })

    it('对于非 JWT token 应该返回 null', () => {
      const consoleSpy = vi.spyOn(console, 'debug').mockImplementation(() => {})
      mockStorage.setItem('test_key', 'not-a-jwt-token')

      expect(tokenManager.getExpirationTime()).toBeNull()
      expect(consoleSpy).toHaveBeenCalledWith('无法解析 token 过期时间')

      consoleSpy.mockRestore()
    })

    it('对于没有 exp 声明的 JWT token 应该返回 null', () => {
      const header = btoa(JSON.stringify({ alg: 'HS256', typ: 'JWT' }))
      const payload = btoa(JSON.stringify({ sub: 'test-user' })) // no exp claim
      const signature = 'test-signature'
      const tokenWithoutExp = `${header}.${payload}.${signature}`

      mockStorage.setItem('test_key', tokenWithoutExp)

      expect(tokenManager.getExpirationTime()).toBeNull()
    })
  })

  describe('different Storage types', () => {
    it('应该能与 localStorage 一起工作', () => {
      // 清理 localStorage
      localStorage.removeItem('test_key')

      const localToken = new AccessToken('test_key', localStorage)
      const testToken = 'localStorage-test-token'

      localToken.set(testToken)
      expect(localToken.get()).toBe(testToken)
      expect(localToken.exists()).toBe(true)

      localToken.remove()
      expect(localToken.get()).toBeNull()
      expect(localToken.exists()).toBe(false)
    })

    it('应该能与 sessionStorage 一起工作', () => {
      // 清理 sessionStorage
      sessionStorage.removeItem('test_key')

      const sessionToken = new AccessToken('test_key', sessionStorage)
      const testToken = 'sessionStorage-test-token'

      sessionToken.set(testToken)
      expect(sessionToken.get()).toBe(testToken)
      expect(sessionToken.exists()).toBe(true)

      sessionToken.remove()
      expect(sessionToken.get()).toBeNull()
      expect(sessionToken.exists()).toBe(false)
    })

    it('应该能与自定义 storage 实现一起工作', () => {
      const customStorage = new MockStorage()
      const customToken = new AccessToken('test_key', customStorage)
      const testToken = 'custom-storage-test-token'

      customToken.set(testToken)
      expect(customToken.get()).toBe(testToken)
      expect(customToken.exists()).toBe(true)

      customToken.remove()
      expect(customToken.get()).toBeNull()
      expect(customToken.exists()).toBe(false)
    })
  })

  describe('edge cases', () => {
    it('应该优雅地处理畸形的 JWT token', () => {
      const consoleSpy = vi.spyOn(console, 'debug').mockImplementation(() => {})

      // 测试各种畸形的 JWT token
      const malformedTokens = [
        'invalid.jwt.token.too.many.parts',
        'invalid.jwt',
        'invalid',
        '.',
        '..',
        'header.invalid-base64.signature',
      ]

      malformedTokens.forEach((token) => {
        mockStorage.setItem('test_key', token)
        expect(tokenManager.isExpired()).toBe(false)
        expect(tokenManager.getExpirationTime()).toBeNull()
      })

      consoleSpy.mockRestore()
    })

    it('应该能处理空的 storage key', () => {
      const emptyKeyToken = new AccessToken('', mockStorage)
      const testToken = 'test-token'

      emptyKeyToken.set(testToken)
      expect(emptyKeyToken.get()).toBe(testToken)
      expect(mockStorage.getItem('')).toBe(testToken)
    })
  })
})
