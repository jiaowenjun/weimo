<template>
  <div v-if="!isEdit" class="memo-view" @dblclick="onEdit">
    <MdPreview :content="memo?.content || ''" />
    <div class="memo-view-footer">
      <span class="footer-left">
        <button
          v-for="tag in memo?.tags"
          :key="tag"
          class="tag"
          @click="treeStore.setSelectedTag(tag)"
        >
          #{{ tag }}
        </button>
      </span>
      <span class="footer-right">
        <span class="timestamp">{{ timestamp }}</span>
        <Menu>
          <button class="menu-trigger">
            <MoreVertical :size="12" />
          </button>
          <template #popper>
            <button class="menu-item" @click="onEdit">
              <PencilLine :size="12" />
              <span>编辑</span>
            </button>
            <button class="menu-item" @click="onDelete">
              <Trash2 :size="12" />
              <span>删除</span>
            </button>
          </template>
        </Menu>
      </span>
    </div>
  </div>
  <div v-if="isEdit" class="memo-edit">
    <MdEditor
      :initialContent="memo?.content_with_tags() || ''"
      :autoFocus="true"
      @cancel="isEdit = false"
      @save="onSave"
    />
  </div>
</template>

<script setup lang="ts">
import { computed, onMounted, ref } from 'vue'
import { Menu } from 'floating-vue'

import MdPreview from '@/components/md/MdPreview.vue'
import MdEditor from '../md/MdEditor.vue'

import { MoreVertical, PencilLine, Trash2 } from 'lucide-vue-next'

import useMemoDeleteEventStore from '@/stores/deleteEvent'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useTreeStore from '@/stores/tree'

import { deleteMemo, getMemo, updateMemo } from '@/service/memo'
import { Memo, type MemoID } from '@/types/memo'

const props = defineProps<{
  id: MemoID
}>()

const memo = ref<Memo | null>(null)

const refreshMemo = async () => {
  memo.value = await getMemo(props.id)
}

onMounted(async () => {
  await refreshMemo()
})

const isEdit = ref(false)

const memoDeleteEventStore = useMemoDeleteEventStore()
const memoCreateEventStore = useMemoCreateEventStore()
const treeStore = useTreeStore()

const timestamp = computed(() => {
  if (!memo.value) return ''
  const date = new Date(memo.value.ct_utc)
  if (Number.isNaN(date.getTime())) return ''
  return date.toLocaleString('zh-CN', {
    year: 'numeric',
    month: 'long',
    day: 'numeric',
    hour: '2-digit',
    minute: '2-digit',
    hour12: false,
  })
})

const onEdit = () => {
  isEdit.value = true
  console.debug(`[MemoView] 笔记 ${props.id} 处于编辑状态`)
}

const onDelete = async () => {
  const id = await deleteMemo(props.id)
  console.debug(`[MemoView] 笔记 ${id} 已删除`)
  memoDeleteEventStore.trigger(id)
}

const onSave = async (content: string) => {
  const memoCreate = Memo.parseContentWithTags(content)
  const id = await updateMemo(props.id, memoCreate)
  console.debug(`[MemoView] 笔记 ${id} 已更新`)
  await refreshMemo()
  isEdit.value = false
  memoCreateEventStore.trigger(id)
}
</script>

<style scoped lang="scss">
button.tag {
  font-size: 0.8rem;
}

button.menu-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;

  padding: 0.5rem;
  border-radius: 0;
  font-size: 0.8rem;
  background-color: var(--color-bg-menu);

  &:hover {
    background-color: var(--color-bg-menu-hover);
  }
}

.memo-view {
  border: 1px solid var(--color-border-panel);
  border-radius: 1rem;

  background-color: var(--color-bg-panel);

  padding: 1rem;
  padding-bottom: 0.5rem;

  display: flex;
  flex-direction: column;
  gap: 0.5rem;

  .memo-view-footer {
    display: flex;
    align-items: center;
    justify-content: space-between;

    .footer-left {
      display: flex;
      align-items: center;
      gap: 0.5rem;
    }

    .footer-right {
      display: flex;
      align-items: center;
      gap: 0.5rem;

      .timestamp {
        color: var(--color-text-label);
        font-size: 0.8rem;
      }
    }
  }
}

.memo-edit {
  background-color: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel-hl);
  border-radius: 1rem;
}
</style>
