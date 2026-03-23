import { type MemoID } from '@/types/memo'
import { ref, computed } from 'vue'

/**
 * 分页功能组合式函数
 * 用于处理数据的分页显示逻辑
 */
export function usePagination() {
  // 每页显示的数据数量
  const pageSize = 10
  // 所有数据的ID列表
  const allIDs = ref<MemoID[]>([])
  // 当前页的起始索引
  const startIdx = ref(0)

  // 是否已经到达最后一页
  const isDone = computed(() => startIdx.value + pageSize >= allIDs.value.length)
  // 当前页需要显示的ID列表
  const nextIDs = computed(() => allIDs.value.slice(startIdx.value, startIdx.value + pageSize))
  // 目前为止已经加载的ID列表
  const idsSoFar = computed(() => allIDs.value.slice(0, startIdx.value + pageSize))

  /**
   * 重置分页状态
   * @param allIds 所有数据的ID列表
   */
  const resetPagination = (allIds: MemoID[]) => {
    startIdx.value = 0
    allIDs.value = allIds
  }

  /**
   * 切换到下一页
   */
  const nextPage = () => {
    startIdx.value += pageSize
  }

  return { nextIDs, idsSoFar, isDone, nextPage, resetPagination }
}
