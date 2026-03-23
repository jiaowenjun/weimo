import axios from 'axios'
import type { UserLogin } from '@/types/user'
import type { Token } from '@/types/auth'
import { API_BASE_URL } from './url'

/**
 * 创建axios实例
 * 配置基础URL和跨域认证支持
 */
const authClient = axios.create({
  baseURL: API_BASE_URL, // API基础地址
  withCredentials: true, // 支持跨域携带cookie
})

/**
 * 用户登录函数
 * @param info - 用户登录信息，包含用户名和密码
 * @returns Promise<string | null> - 登录成功返回访问令牌，失败返回null
 */
export const login = async (info: UserLogin): Promise<string | null> => {
  const url = `/auth/login`
  console.debug('请求登录', url, info)

  try {
    const response = await authClient.post<Token>(url, info)
    console.debug('登录成功', response.data)
    return response.data.token
  } catch (error) {
    console.warn('登录失败', error)
    return null
  }
}

/**
 * 刷新访问令牌函数
 * 使用 Cookie 刷新过期的访问令牌
 * @returns Promise<string | null> - 刷新成功返回新的访问令牌，失败返回null
 */
export const refreshAccessToken = async (): Promise<string | null> => {
  const url = `/auth/refresh`
  console.debug('请求刷新token', url)

  try {
    // 发送请求（自动携带 Refresh Token Cookie）
    const response = await authClient.post<Token>(url)
    console.debug('刷新token成功', response.data)
    return response.data.token
  } catch (error) {
    console.warn('刷新token失败', error)
    return null
  }
}
