import useLoading from '@/composables/useLoading'
import { getTagTree as getTagTreeApi } from '@/service/tag'

const useTagTree = () => {
  const { isLoading, withLoading } = useLoading()

  const getTagTree = async () => {
    return withLoading(getTagTreeApi)
  }

  return { isLoading, getTagTree }
}

export default useTagTree
