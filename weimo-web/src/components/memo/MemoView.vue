<template>
  <div v-if="!isEdit" class="memo-view" @dblclick="onEdit">
    <MdPreview :content="memo?.content || ''" />
    <div class="memo-view-footer">
      <span class="footer-left">
        <button
          v-for="tag in memo?.tags"
          :key="tag"
          type="button"
          class="tag"
          @click="treeStore.setSelectedTag(tag)"
        >
          #{{ tag }}
        </button>
      </span>
      <span class="footer-right">
        <span class="timestamp">{{ timestamp }}</span>
        <button type="button" class="btn-edit-inline" title="编辑" @click="onEdit">编辑</button>
        <Menu>
          <button type="button" class="menu-trigger">
            <MoreVertical :size="12" />
          </button>
          <template #popper>
            <button type="button" class="menu-item" @click="onEdit">
              <PencilLine :size="12" />
              <span>编辑</span>
            </button>
            <button type="button" class="menu-item" @click="requestDelete">
              <Trash2 :size="12" />
              <span>删除</span>
            </button>
          </template>
        </Menu>
      </span>
    </div>
    <ConfirmDialog
      v-model="deleteDialogOpen"
      title="删除笔记"
      message="确定删除这条笔记？此操作无法撤销。"
      confirm-label="删除"
      cancel-label="取消"
      @confirm="confirmDelete"
    />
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
import ConfirmDialog from '@/components/ui/ConfirmDialog.vue'

import { MoreVertical, PencilLine, Trash2 } from 'lucide-vue-next'

import useMemoDeleteEventStore from '@/stores/deleteEvent'
import useMemoCreateEventStore from '@/stores/saveEvent'
import useTreeStore from '@/stores/tree'
import useToast from '@/composables/useToast'

import { deleteMemo, getMemo, updateMemo } from '@/service/memo'
import { Memo, type MemoID } from '@/types/memo'
import { toUserMessage } from '@/utils/errorMessage'
import { devDebug } from '@/utils/devLog'

const props = defineProps<{
  id: MemoID
}>()

const memo = ref<Memo | null>(null)
const toast = useToast()

const refreshMemo = async () => {
  try {
    memo.value = await getMemo(props.id)
  } catch (e) {
    toast.error(toUserMessage(e, '加载笔记失败'))
  }
}

onMounted(async () => {
  await refreshMemo()
})

const isEdit = ref(false)
const deleteDialogOpen = ref(false)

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
  devDebug(`[MemoView] 笔记 ${props.id} 处于编辑状态`)
}

const requestDelete = () => {
  deleteDialogOpen.value = true
}

const confirmDelete = async () => {
  try {
    const id = await deleteMemo(props.id)
    devDebug(`[MemoView] 笔记 ${id} 已删除`)
    memoDeleteEventStore.trigger(id)
    toast.success('已删除')
  } catch (e) {
    toast.error(toUserMessage(e, '删除失败'))
  }
}

const onSave = async (content: string) => {
  try {
    const memoCreate = Memo.parseContentWithTags(content)
    const id = await updateMemo(props.id, memoCreate)
    devDebug(`[MemoView] 笔记 ${id} 已更新`)
    await refreshMemo()
    isEdit.value = false
    memoCreateEventStore.trigger(id)
    toast.success('已保存')
  } catch (e) {
    toast.error(toUserMessage(e, '保存失败'))
  }
}
</script>

<style scoped lang="scss">
button.tag {
  font-size: 0.8rem;
}

.btn-edit-inline {
  font-size: 0.75rem;
  padding: 0.2rem 0.45rem;
  color: var(--color-text-label);
  border-radius: 0.35rem;

  &:hover {
    color: var(--color-text);
    background: var(--color-bg-menu-hover);
  }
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
      flex-wrap: wrap;
      min-width: 0;
    }

    .footer-right {
      display: flex;
      align-items: center;
      gap: 0.35rem;
      flex-shrink: 0;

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
