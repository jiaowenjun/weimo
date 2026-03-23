import { type MemoID } from '@/types/memo'
import { ref, computed } from 'vue'

/**
 * 分页：首屏展示 [0, pageSize)，每次「加载更多」再扩展 window。
 */
export function usePagination() {
  const pageSize = 10
  const allIDs = ref<MemoID[]>([])
  const startIdx = ref(0)

  const isEmpty = computed(() => allIDs.value.length === 0)
  const hasMore = computed(() => startIdx.value + pageSize < allIDs.value.length)
  const visibleEnd = computed(() => Math.min(startIdx.value + pageSize, allIDs.value.length))
  const idsSoFar = computed(() => allIDs.value.slice(0, visibleEnd.value))
  const totalCount = computed(() => allIDs.value.length)
  const visibleCount = computed(() => idsSoFar.value.length)

  const resetPagination = (allIds: MemoID[]) => {
    startIdx.value = 0
    allIDs.value = allIds
  }

  const nextPage = () => {
    if (!hasMore.value) return
    startIdx.value += pageSize
  }

  return { pageSize, idsSoFar, totalCount, visibleCount, isEmpty, hasMore, nextPage, resetPagination }
}
