<template>
  <div class="header surface-card surface-card--chrome">
    <div class="header-main">
      <div class="header-left">
        <NButton
          v-if="showNavToggle"
          quaternary
          circle
          size="small"
          class="nav-toggle"
          aria-label="打开标签侧栏"
          @click="emit('toggle-nav')"
        >
          <template #icon>
            <Menu :size="18" />
          </template>
        </NButton>
        <RouterLink to="/me" class="brand" title="Weimo">Weimo</RouterLink>
        <span class="filter-pill" :title="filterTitle">{{ filterLabel }}</span>
      </div>
      <div class="header-right">
        <NButton
          quaternary
          circle
          size="small"
          class="theme-toggle"
          :aria-label="isDark ? '切换为浅色' : '切换为深色'"
          :title="isDark ? '浅色' : '深色'"
          @click="toggleTheme"
        >
          <template #icon>
            <Sun v-if="isDark" :size="18" />
            <Moon v-else :size="18" />
          </template>
        </NButton>
        <template v-if="isLoading">
          <div class="header-skeleton">
            <NSkeleton class="sk-nick" height="0.875rem" width="7rem" round />
          </div>
        </template>
        <div v-else class="avatar">
          <span class="nickname">{{ me?.nickname }}</span>
        </div>
        <NButton v-if="!isLoading" quaternary size="small" @click="handleLogout">登出</NButton>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed, ref, onMounted } from 'vue'
import { RouterLink } from 'vue-router'
import { Menu, Moon, Sun } from 'lucide-vue-next'
import router from '@/router'

import useMe from '@/composables/useMe'
import useLogin from '@/composables/useLogin'
import { isDark } from '@/composables/useDarkMode'
import useTreeStore from '@/stores/tree'

import type { User } from '@/types/user'

defineProps<{
  showNavToggle?: boolean
}>()

const emit = defineEmits<{
  'toggle-nav': []
}>()

const treeStore = useTreeStore()
const { isLoading, getMe } = useMe()
const { logout } = useLogin()

const me = ref<User | null>(null)

const filterLabel = computed(() => {
  const tag = treeStore.selectedTag
  if (!tag) return '全部标签'
  return tag.length > 28 ? `${tag.slice(0, 28)}…` : tag
})

const filterTitle = computed(() => {
  const tag = treeStore.selectedTag
  return tag ? `当前筛选：${tag}` : '当前筛选：全部标签'
})

const handleLogout = async () => {
  logout()
  router.push('/')
}

const refreshInfo = async () => {
  me.value = await getMe()
}

function toggleTheme() {
  isDark.value = !isDark.value
}

onMounted(async () => {
  await refreshInfo()
})
</script>

<style scoped>
.header {
  grid-area: header;

  padding: 0.55rem 0.85rem;
  min-height: 2.75rem;
}

.header-main {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 0.75rem;
  flex-wrap: wrap;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
  flex: 1;
}

.header-right {
  display: flex;
  align-items: center;
  gap: 0.35rem;
  flex-shrink: 0;
}

.brand {
  font-weight: 600;
  font-size: var(--text-section);
  letter-spacing: -0.02em;
  color: var(--color-text-title);
  text-decoration: none;
  flex-shrink: 0;
  transition: color var(--duration-app) var(--ease-app);
}

.brand:hover {
  color: var(--theme50);
}

.filter-pill {
  font-size: var(--text-caption);
  color: var(--color-text-label);
  padding: 0.2rem 0.5rem;
  border-radius: var(--radius-app-sm);
  background: var(--color-bg-app);
  border: 1px solid var(--color-border-panel);
  max-width: min(40vw, 14rem);
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.header-skeleton {
  display: flex;
  align-items: center;
  min-height: 1.25rem;
}

.sk-nick {
  border-radius: var(--radius-app-sm);
}

.nickname {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
  font-weight: 500;
  font-size: var(--text-caption);
  max-width: 8rem;
}

.theme-toggle {
  color: var(--color-text-btn);
}
</style>
