<template>
  <div class="home">
    <div class="home-inner surface-card home-card">
      <h1 class="home-title">Weimo</h1>
      <p class="home-desc">轻量笔记与标签，专注记录与回顾。</p>
      <div v-if="loggedIn" class="home-actions">
        <NButton type="primary" @click="router.push('/me')">进入应用</NButton>
      </div>
      <div v-else class="home-actions">
        <NButton type="primary" @click="router.push('/login')">登录</NButton>
        <NButton @click="router.push('/register')">注册</NButton>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { useRouter } from 'vue-router'
import { accessToken } from '@/utils/token'

const router = useRouter()
const loggedIn = computed(() => accessToken.exists())
</script>

<style scoped lang="scss">
.home {
  min-height: 100%;
  display: flex;
  align-items: center;
  justify-content: center;
  padding: 2.5rem 1rem;
}

.home-card {
  text-align: center;
  max-width: 26rem;
  padding: 2.25rem 2rem;
  box-shadow: var(--shadow-panel-md);
}

.home-title {
  font-size: 1.85rem;
  font-weight: 700;
  letter-spacing: -0.03em;
  margin-bottom: 0.55rem;
  color: var(--color-text);
  line-height: 1.2;
}

.home-desc {
  font-size: 0.9375rem;
  line-height: 1.55;
  color: var(--color-text-label);
  margin-bottom: 1.5rem;
}

.home-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.65rem;
  justify-content: center;
}
</style>
