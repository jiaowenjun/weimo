import type { User } from '@/types/user'
import { apiClient } from './client'
import { devDebug } from '@/utils/devLog'

/**
 * 获取用户信息
 * @returns 返回用户信息，失败返回 null
 */
export const getMe = async (): Promise<User | null> => {
  devDebug('请求用户信息')
  try {
    const response = await apiClient.get<User>('/me')
    devDebug('请求用户信息成功', response.data)
    return response.data
  } catch (error) {
    console.warn('请求用户信息失败', error)
    return null
  }
}

/**
 * 删除当前用户
 * @returns 是否成功删除
 */
export const deleteMe = async (): Promise<boolean> => {
  devDebug('请求删除用户')
  try {
    await apiClient.delete('/me')
    devDebug('请求删除用户成功')
    return true
  } catch (error) {
    console.warn('请求删除用户失败', error)
    return false
  }
}
