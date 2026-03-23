<template>
  <div class="header">
    <div v-if="!isLoading" class="avatar">
      <span class="nickname">{{ me?.nickname }}</span>
    </div>
    <div v-if="!isLoading" class="actions">
      <button @click="handleLogout">登出</button>
    </div>
    <div v-if="isLoading" class="loading">加载中...</div>
  </div>
</template>

<script setup lang="ts">
import { ref, onMounted } from 'vue'
import router from '@/router'

import useMe from '@/composables/useMe'
import useLogin from '@/composables/useLogin'

import type { User } from '@/types/user'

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

  display: flex;
  justify-content: space-between;
  align-items: center;
}
</style>
