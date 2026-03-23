import { describe, expect, it } from 'vitest'
import { usePagination } from '../usePagination'

describe('usePagination', () => {
  it('isEmpty when no ids', () => {
    const { resetPagination, isEmpty, hasMore, idsSoFar } = usePagination()
    resetPagination([])
    expect(isEmpty.value).toBe(true)
    expect(hasMore.value).toBe(false)
    expect(idsSoFar.value).toEqual([])
  })

  it('hasMore until window covers all ids', () => {
    const { resetPagination, isEmpty, hasMore, nextPage, idsSoFar } = usePagination()
    const ids = Array.from({ length: 25 }, (_, i) => i + 1)
    resetPagination(ids)
    expect(isEmpty.value).toBe(false)
    expect(hasMore.value).toBe(true)
    expect(idsSoFar.value.length).toBe(10)
    nextPage()
    expect(idsSoFar.value.length).toBe(20)
    nextPage()
    expect(hasMore.value).toBe(false)
    expect(idsSoFar.value.length).toBe(25)
  })

  it('totalCount and visibleCount track ids and window', () => {
    const { resetPagination, nextPage, totalCount, visibleCount, idsSoFar } = usePagination()
    const ids = [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]
    resetPagination(ids)
    expect(totalCount.value).toBe(11)
    expect(visibleCount.value).toBe(10)
    expect(visibleCount.value).toBe(idsSoFar.value.length)
    nextPage()
    expect(visibleCount.value).toBe(11)
  })
})
