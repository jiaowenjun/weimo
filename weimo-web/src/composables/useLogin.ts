import { login as loginApi } from '@/service/auth'
import { accessToken } from '@/utils/token'
import type { UserLogin } from '@/types/user'
import useLoading from './useLoading'

/**
 * 提供登录和登出功能，自动管理 token 的存储和刷新
 */
const useLogin = () => {
  const { isLoading, withLoading } = useLoading()

  /**
   * 用户登录函数
   * @param info 用户登录信息（用户名、密码）
   * @returns 是否登录成功
   */
  const login = async (info: UserLogin) => {
    const token = await withLoading(loginApi, info)
    if (token) {
      // 如果获取到token，则保存到本地存储
      accessToken.set(token)
      return true
    } else {
      // 如果没有获取到token，则清除本地存储的token
      accessToken.remove()
      return false
    }
  }

  /**
   * 用户登出函数
   * 清除本地存储的访问token
   */
  const logout = () => {
    accessToken.remove()
  }

  return { isLoading, login, logout }
}

export default useLogin
