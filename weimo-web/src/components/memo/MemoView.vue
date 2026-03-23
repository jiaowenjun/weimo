<template>
  <div v-if="!isEdit" class="memo-view surface-card surface-card--interactive" @dblclick="onEdit">
    <MdPreview :content="memo?.content || ''" />
    <div class="memo-view-footer">
      <span class="footer-left">
        <button
          v-for="tag in memo?.tags"
          :key="tag"
          type="button"
          class="tag-chip"
          @click="treeStore.setSelectedTag(tag)"
        >
          #{{ tag }}
        </button>
      </span>
      <span class="footer-right">
        <span class="timestamp">{{ timestamp }}</span>
        <button
          type="button"
          class="btn btn-secondary btn-sm btn-edit-inline"
          title="编辑此笔记"
          aria-label="编辑此笔记"
          @click="onEdit"
        >
          编辑
        </button>
        <Menu>
          <button type="button" class="btn btn-ghost btn-icon menu-trigger">
            <MoreVertical :size="14" />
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
  <div v-if="isEdit" class="memo-edit surface-card">
    <MdEditor
      :initial-content="memo?.content_with_tags() || ''"
      :auto-focus="true"
      :saving="saving"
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
const saving = ref(false)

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
  saving.value = true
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
  } finally {
    saving.value = false
  }
}
</script>

<style scoped lang="scss">
button.menu-item {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  width: 100%;
  padding: 0.5rem 0.65rem;
  border-radius: var(--radius-app-sm);
  font-size: 0.8rem;
  background-color: var(--color-bg-menu);
  border: none;
  cursor: pointer;
  text-align: left;
  color: var(--color-text);
  transition: background-color var(--duration-app) var(--ease-app);

  &:hover {
    background-color: var(--color-bg-menu-hover);
  }
}

.memo-view {
  padding: 1rem 1rem 0.65rem;
  display: flex;
  flex-direction: column;
  gap: 0.5rem;

  .memo-view-footer {
    /* 与 main.css `.tag-chip` 纵向节奏一致，供页脚内 chip / 编辑按钮共用 */
    --memo-footer-inline-py: 0.12rem;
    --memo-footer-inline-lh: 1.3;
    --memo-footer-inline-px-chip: 0.5rem;

    border-top: 1px solid var(--color-border-line);
    padding-top: 0.55rem;
    margin-top: 0.15rem;

    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 0.5rem;

    .footer-left {
      display: flex;
      align-items: center;
      gap: 0.5rem;
      flex-wrap: wrap;
      min-width: 0;
    }

    .tag-chip {
      font-size: var(--text-caption);
      padding-block: var(--memo-footer-inline-py);
      padding-inline: var(--memo-footer-inline-px-chip);
      line-height: var(--memo-footer-inline-lh);
    }

    .footer-right {
      display: flex;
      align-items: center;
      gap: 0.35rem;
      flex-shrink: 0;

      .timestamp {
        color: var(--color-text-label);
        font-size: var(--text-caption);
      }

      .btn {
        font-size: var(--text-caption);
      }

      .btn-edit-inline {
        flex-shrink: 0;
        padding-block: var(--memo-footer-inline-py);
        padding-inline: 0.65rem;
        line-height: var(--memo-footer-inline-lh);
      }
    }
  }
}

.memo-edit {
  padding: 0;
  overflow: hidden;
  border-color: var(--color-border-panel-hl);
}
</style>
