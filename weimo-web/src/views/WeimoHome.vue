<template>
  <div class="home">
    <div class="home-inner surface-card home-card">
      <h1 class="home-title">Weimo</h1>
      <p class="home-desc">轻量笔记与标签，专注记录与回顾。</p>
      <div v-if="loggedIn" class="home-actions">
        <RouterLink class="btn btn-primary" to="/me">进入应用</RouterLink>
      </div>
      <div v-else class="home-actions">
        <RouterLink class="btn btn-primary" to="/login">登录</RouterLink>
        <RouterLink class="btn btn-secondary" to="/register">注册</RouterLink>
      </div>
    </div>
  </div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import { accessToken } from '@/utils/token'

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
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: -0.03em;
  margin-bottom: 0.75rem;
  color: var(--color-text);
}

.home-desc {
  font-size: 1rem;
  line-height: 1.6;
  color: var(--color-text-label);
  margin-bottom: 1.75rem;
}

.home-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  justify-content: center;
}
</style>
