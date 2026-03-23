import { ref } from 'vue'
import { defineStore } from 'pinia'
import type { MemoID } from '@/types/memo'
import { devDebug } from '@/utils/devLog'

const useMemoCreateEventStore = defineStore('memoCreateEvent', () => {
  const event = ref<MemoID | null>(null)

  const trigger = (id: MemoID) => {
    devDebug(`[useMemoCreateEventStore] 触发笔记创建事件 ${id}`)
    event.value = id
  }

  return { event, trigger }
})

export default useMemoCreateEventStore
