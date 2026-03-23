import axios from 'axios'
import { refreshAccessToken } from './auth'
import router from '@/router'
import { API_BASE_URL } from './url'
import useTokenStore from '@/stores/token'

const tokenStore = useTokenStore()

// 设置axios拦截器，添加token到请求头
export const apiClient = axios.create({
  baseURL: API_BASE_URL,
  withCredentials: true,
})

// 请求拦截器，添加token到请求头
apiClient.interceptors.request.use(
  (config) => {
    const token = tokenStore.token
    if (token) {
      config.headers.Authorization = `Bearer ${token}`
    }
    if (import.meta.env.DEV) console.debug('请求拦截器', config.method, config.url)
    return config
  },
  (error) => {
    return Promise.reject(error)
  },
)

// 响应拦截器，处理token过期的情况
apiClient.interceptors.response.use(
  (response) => {
    if (import.meta.env.DEV) console.debug('响应拦截器', response.status, response.data)
    return response
  },
  async (error) => {
    const originalRequest = error.config
    // 如果是401错误，尝试刷新token
    if (error.response?.status === 401) {
      if (import.meta.env.DEV) console.debug('响应拦截器401错误', error)
      // 刷新token
      const token = await refreshAccessToken()
      if (token) {
        // 存储新token
        tokenStore.setToken(token)
        // 重新发送请求
        return apiClient(originalRequest)
      } else {
        // 如果刷新token失败，清除本地token并跳转到登录页
        tokenStore.removeToken()
        router.push('/login')
        return Promise.reject(error)
      }
    }
    return Promise.reject(error)
  },
)
