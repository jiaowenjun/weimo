import useLoading from '@/composables/useLoading'
import { getMe as getMeApi } from '@/service/me'

/**
 * 提供获取用户信息和统计信息的功能
 */
const useMe = () => {
  const { isLoading, withLoading } = useLoading()

  /**
   * 获取用户信息
   * @returns 用户信息或 null
   */
  const getMe = async () => {
    return withLoading(getMeApi)
  }

  return { isLoading, getMe }
}

export default useMe
