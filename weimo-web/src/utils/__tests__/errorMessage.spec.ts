import axios from 'axios'
import { describe, expect, it } from 'vitest'
import { toUserMessage } from '../errorMessage'

describe('toUserMessage', () => {
  it('reads backend error field from AxiosError', () => {
    const err = axios.AxiosError.from(
      new Error('fail'),
      '400',
      { status: 400 } as never,
      {},
      { data: { error: '用户名 x 不合法' }, status: 400 } as never,
    )
    expect(toUserMessage(err)).toBe('用户名 x 不合法')
  })

  it('maps 401 without body', () => {
    const err = axios.AxiosError.from(
      new Error('fail'),
      '401',
      { status: 401 } as never,
      {},
      { status: 401 } as never,
    )
    expect(toUserMessage(err)).toBe('未授权，请重新登录')
  })

  it('uses fallback for unknown', () => {
    expect(toUserMessage(undefined, '自定义')).toBe('自定义')
  })
})
