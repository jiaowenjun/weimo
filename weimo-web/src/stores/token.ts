import { ref } from 'vue'
import { defineStore } from 'pinia'
import { accessToken } from '@/utils/token'

// 管理访问令牌
const useTokenStore = defineStore('token', () => {
  // 从本地存储获取访问令牌
  const token = ref<string | null>(accessToken.get())

  // 刷新访问令牌
  const setToken = (newToken: string) => {
    accessToken.set(newToken)
    token.value = newToken
  }

  // 移除访问令牌
  const removeToken = () => {
    accessToken.remove()
    token.value = null
  }

  return { token, setToken, removeToken }
})

export default useTokenStore
