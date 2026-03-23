import { type TagTree } from '@/types/tag'
import { apiClient } from './client'

export const getTagTree = async (): Promise<TagTree | null> => {
  console.debug('请求标签树数据')
  try {
    const response = await apiClient.get<TagTree>('/tag/meta')
    console.debug('请求标签树成功', response.data)
    return response.data
  } catch (error) {
    console.warn('请求标签树失败', error)
    return null
  }
}
