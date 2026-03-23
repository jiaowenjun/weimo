import useLoading from '@/composables/useLoading'
import { getStats as getStatsApi } from '@/service/stats'

/**
 * 提供获取用户信息和统计信息的功能
 */
const useStats = () => {
  const { isLoading, withLoading } = useLoading()

  /**
   * 获取统计信息
   * @returns 统计信息或 null
   */
  const getStats = async () => {
    return withLoading(getStatsApi)
  }

  return { isLoading, getStats }
}

export default useStats
