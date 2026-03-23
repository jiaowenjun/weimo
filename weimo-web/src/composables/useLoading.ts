import { ref } from 'vue'

// 管理网络请求加载状态
const useLoading = () => {
  /**
   * 是否正在加载
   */
  const isLoading = ref(false)

  /**
   * 开始加载
   */
  const startLoading = () => {
    isLoading.value = true
  }

  /**
   * 停止加载
   */
  const stopLoading = () => {
    isLoading.value = false
  }

  /**
   * 包装异步函数，自动管理加载状态
   *
   * @template T - 异步函数的返回值类型
   * @template Args - 异步函数的参数类型数组
   * @param fn - 要执行的异步函数
   * @param args - 传递给异步函数的参数
   * @returns Promise<T> - 返回异步函数的执行结果
   */
  const withLoading = async <T, Args extends unknown[]>(
    fn: (...args: Args) => Promise<T>,
    ...args: Args
  ): Promise<T> => {
    startLoading()
    try {
      const result = await fn(...args)
      return result
    } finally {
      stopLoading()
    }
  }

  return { isLoading, startLoading, stopLoading, withLoading }
}

export default useLoading
