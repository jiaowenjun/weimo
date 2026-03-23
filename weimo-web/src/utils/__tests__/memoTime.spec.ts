import { describe, it, expect } from 'vitest'
import { memoUtcArrayToIso } from '../memoTime'

describe('memoUtcArrayToIso', () => {
  it('should parse examples from backend', () => {
    expect(memoUtcArrayToIso([2014, 142, 1, 0, 0, 0, 0, 0, 0])).toBe('2014-05-22T01:00:00.000Z')
    expect(memoUtcArrayToIso([2025, 146, 15, 2, 26, 26766080, 0, 0, 0])).toBe(
      '2025-05-26T15:02:26.026Z',
    )
  })

  it('should handle leap year ordinal day', () => {
    expect(memoUtcArrayToIso([2024, 60, 0, 0, 0, 0, 0, 0, 0])).toBe('2024-02-29T00:00:00.000Z')
  })

  it('should apply offset to get UTC instant', () => {
    expect(memoUtcArrayToIso([2025, 146, 15, 2, 26, 0, 8, 0, 0])).toBe('2025-05-26T07:02:26.000Z')
  })

  it('should return null for invalid input', () => {
    expect(memoUtcArrayToIso(null)).toBeNull()
    expect(memoUtcArrayToIso([2025, 367, 0, 0, 0, 0, 0, 0, 0])).toBeNull()
    expect(memoUtcArrayToIso([2025, 1, 0, 0, 0])).toBeNull()
  })
})

