import type { Stats } from '@/types/stats'
import { apiClient } from './client'

/**
 * 获取用户的统计数据
 * @returns 返回用户统计信息，失败返回 null
 */
export const getStats = async (): Promise<Stats | null> => {
  console.debug('请求用户统计')
  try {
    const response = await apiClient.get<Stats>('/me/stats')
    console.debug('请求用户统计成功', response.data)
    return response.data
  } catch (error) {
    console.warn('请求用户统计失败', error)
    return null
  }
}
