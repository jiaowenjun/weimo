import axios from 'axios'
import type { User, UserCreate, UserLogin } from '@/types/user'
import type { Token } from '@/types/auth'
import { API_BASE_URL } from './url'
import { devDebug } from '@/utils/devLog'

/**
 * 创建axios实例
 * 配置基础URL和跨域认证支持
 */
const authClient = axios.create({
  baseURL: API_BASE_URL, // API基础地址
  withCredentials: true, // 支持跨域携带cookie
})

/**
 * 注册新用户（成功返回用户信息，不含 access token；需再调用 login）
 */
export const registerUser = async (info: UserCreate): Promise<User> => {
  devDebug('请求注册', '/auth/register', { ...info, password: '***' })
  const { data } = await authClient.post<User>('/auth/register', info)
  return data
}

/**
 * 用户登录；失败时抛出 Axios 错误，由调用方处理提示
 */
export const login = async (info: UserLogin): Promise<string> => {
  devDebug('请求登录', '/auth/login', { ...info, password: '***' })
  const response = await authClient.post<Token>('/auth/login', info)
  return response.data.token
}

/**
 * 刷新访问令牌函数
 * 使用 Cookie 刷新过期的访问令牌
 * @returns Promise<string | null> - 刷新成功返回新的访问令牌，失败返回null
 */
export const refreshAccessToken = async (): Promise<string | null> => {
  devDebug('请求刷新 token', '/auth/refresh')

  try {
    const response = await authClient.post<Token>('/auth/refresh')
    return response.data.token
  } catch (error) {
    devDebug('刷新 token 失败', error)
    return null
  }
}
