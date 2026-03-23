import useLoading from '@/composables/useLoading'
import { getMemoIds as getMemoIdsApi } from '@/service/memo'
import type { Tag } from '@/types/tag'

/**
 * 提供获取笔记列表的功能
 */
const useMemoIds = () => {
  const { isLoading, withLoading } = useLoading()

  /**
   * 获取统计信息
   * @returns 统计信息或 null
   */
  const getMemoIds = async (tag: Tag) => {
    return withLoading(getMemoIdsApi, tag)
  }

  return { isLoading, getMemoIds }
}

export default useMemoIds
