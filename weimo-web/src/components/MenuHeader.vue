<template>
  <div class="header">
    <div class="header-left">
      <button
        v-if="showNavToggle"
        type="button"
        class="nav-toggle"
        aria-label="打开标签侧栏"
        @click="emit('toggle-nav')"
      >
        <Menu :size="18" />
      </button>
      <div v-if="!isLoading" class="avatar">
        <span class="nickname">{{ me?.nickname }}</span>
      </div>
    </div>
    <div v-if="!isLoading" class="actions">
      <button type="button" @click="handleLogout">登出</button>
    </div>
    <div v-if="isLoading" class="loading">加载中…</div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import { Menu } from 'lucide-vue-next'
import router from '@/router'

import useMe from '@/composables/useMe'
import useLogin from '@/composables/useLogin'

import type { User } from '@/types/user'

defineProps<{
  showNavToggle?: boolean
}>()

const emit = defineEmits<{
  'toggle-nav': []
}>()

const { isLoading, getMe } = useMe()
const { logout } = useLogin()

const me = ref<User | null>(null)

const handleLogout = async () => {
  logout()
  router.push('/')
}

const refreshInfo = async () => {
  me.value = await getMe()
}

onMounted(async () => {
  await refreshInfo()
})
</script>

<style scoped>
.header {
  grid-area: header;

  background-color: var(--color-bg-panel);
  border: 1px solid var(--color-border-panel);
  border-radius: 1rem;

  padding-left: 1rem;
  padding-right: 1rem;
  min-height: 2.5rem;

  display: flex;
  justify-content: space-between;
  align-items: center;
}

.header-left {
  display: flex;
  align-items: center;
  gap: 0.5rem;
  min-width: 0;
}

.nav-toggle {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.35rem;
  border-radius: 0.5rem;
  color: var(--color-text);
}

.nickname {
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}

.loading {
  font-size: 0.9rem;
  color: var(--color-text-label);
}
</style>
