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
        <NDropdown trigger="click" :options="moreMenuOptions" @select="onMoreSelect">
          <button type="button" class="btn btn-ghost btn-icon menu-trigger" aria-label="更多操作">
            <MoreVertical :size="14" />
          </button>
        </NDropdown>
      </span>
    </div>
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
import { computed, h, onMounted, ref } from 'vue'
import { useDialog } from 'naive-ui'

import MdPreview from '@/components/md/MdPreview.vue'
import MdEditor from '../md/MdEditor.vue'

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
const dialog = useDialog()

const moreMenuOptions = [
  {
    label: '编辑',
    key: 'edit',
    icon: () => h(PencilLine, { size: 12, strokeWidth: 2 }),
  },
  {
    label: '删除',
    key: 'delete',
    icon: () => h(Trash2, { size: 12, strokeWidth: 2 }),
  },
]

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

const onMoreSelect = (key: string | number) => {
  if (key === 'edit') onEdit()
  else if (key === 'delete') requestDelete()
}

const requestDelete = () => {
  dialog.warning({
    title: '删除笔记',
    content: '确定删除这条笔记？此操作无法撤销。',
    positiveText: '删除',
    negativeText: '取消',
    onPositiveClick: async () => {
      try {
        const id = await deleteMemo(props.id)
        devDebug(`[MemoView] 笔记 ${id} 已删除`)
        memoDeleteEventStore.trigger(id)
        toast.success('已删除')
      } catch (e) {
        toast.error(toUserMessage(e, '删除失败'))
        return false
      }
    },
  })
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
