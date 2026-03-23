<template>
  <div class="home">
    <div class="home-inner">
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
  padding: 2rem 1rem;
}

.home-inner {
  text-align: center;
  max-width: 24rem;
}

.home-title {
  font-size: 2rem;
  font-weight: 700;
  letter-spacing: -0.02em;
  margin-bottom: 0.75rem;
  color: var(--color-text);
}

.home-desc {
  font-size: 1rem;
  line-height: 1.55;
  color: var(--color-text-label);
  margin-bottom: 1.75rem;
}

.home-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.75rem;
  justify-content: center;
}

.btn {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  padding: 0.55rem 1.25rem;
  border-radius: 0.5rem;
  font-size: 1rem;
  font-weight: 500;
  text-decoration: none;
  transition:
    filter 0.15s ease,
    background-color 0.15s ease;
}

.btn-primary {
  background: var(--theme40);
  color: var(--theme90);

  &:hover {
    filter: brightness(1.06);
  }

  &:focus-visible {
    outline: 2px solid var(--theme45);
    outline-offset: 2px;
  }
}

.btn-secondary {
  background: transparent;
  color: var(--color-text);
  border: 1px solid var(--color-border-panel);

  &:hover {
    background: var(--color-bg-menu-hover);
  }

  &:focus-visible {
    outline: 2px solid var(--theme45);
    outline-offset: 2px;
  }
}
</style>
