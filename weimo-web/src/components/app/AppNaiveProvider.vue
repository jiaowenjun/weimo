<script setup lang="ts">
/**
 * 全局 Naive 门面：集中 NConfigProvider 与 darkTheme，业务组件不直接 import darkTheme。
 * 边界说明见 src/naive/theme-overrides.ts 顶部注释。
 */
import { computed } from 'vue'
import { NConfigProvider, NDialogProvider, NMessageProvider, darkTheme } from 'naive-ui'
import { isDark } from '@/composables/useDarkMode'
import { themeOverrides } from '@/naive/theme-overrides'

/** 与原 stores/toast DEFAULT_DURATION_MS 一致 */
const MESSAGE_DURATION_MS = 4000

const naiveTheme = computed(() => (isDark.value ? darkTheme : null))
</script>

<template>
  <NConfigProvider :theme="naiveTheme" :theme-overrides="themeOverrides">
    <!-- Message 在外、Dialog 在内，便于弹窗内调用 useMessage（Naive 推荐嵌套顺序） -->
    <NMessageProvider :duration="MESSAGE_DURATION_MS" placement="bottom" :max="8">
      <NDialogProvider>
        <slot />
      </NDialogProvider>
    </NMessageProvider>
  </NConfigProvider>
</template>
