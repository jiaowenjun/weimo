import { ref } from 'vue'
import { defineStore } from 'pinia'
import type { MemoID } from '@/types/memo'

const useMemoCreateEventStore = defineStore('memoCreateEvent', () => {
  const event = ref<MemoID | null>(null)

  const trigger = (id: MemoID) => {
    console.debug(`[useMemoCreateEventStore] 触发笔记创建事件 ${id}`)
    event.value = id
  }

  return { event, trigger }
})

export default useMemoCreateEventStore
