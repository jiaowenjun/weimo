import { describe, expect, it } from 'vitest'
import { safeRedirectPath } from '../safeRedirect'

describe('safeRedirectPath', () => {
  it('allows internal path with query', () => {
    expect(safeRedirectPath('/me?tab=1')).toBe('/me?tab=1')
  })

  it('rejects protocol-relative', () => {
    expect(safeRedirectPath('//evil.com')).toBeNull()
  })

  it('rejects non-string and empty', () => {
    expect(safeRedirectPath(null)).toBeNull()
    expect(safeRedirectPath('')).toBeNull()
  })
})
