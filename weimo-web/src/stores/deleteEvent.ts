import { ref } from 'vue'
import { defineStore } from 'pinia'
import type { MemoID } from '@/types/memo'
import { devDebug } from '@/utils/devLog'

const useMemoDeleteEventStore = defineStore('memoDeleteEvent', () => {
  const event = ref<number>(0)

  const trigger = (id: MemoID) => {
    devDebug(`[useMemoDeleteEventStore] 触发笔记删除事件 ${id}`)
    event.value++
  }

  return { event, trigger }
})

export default useMemoDeleteEventStore
