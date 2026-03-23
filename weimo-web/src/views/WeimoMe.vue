<template>
  <div class="weimo-me" :class="{ 'weimo-me--narrow': isNarrow }">
    <MenuHeader
      :show-nav-toggle="isNarrow"
      @toggle-nav="drawerOpen = !drawerOpen"
    />
    <div
      v-if="isNarrow && drawerOpen"
      class="drawer-backdrop drawer-backdrop-motion"
      aria-hidden="true"
      @click="drawerOpen = false"
    />
    <aside
      class="sidebar-wrap"
      :class="{ 'sidebar-wrap--open': !isNarrow || drawerOpen }"
    >
      <SideBar />
    </aside>
    <MainContent />
  </div>
</template>

<script setup lang="ts">
import { ref, watch } from 'vue'
import { useMediaQuery } from '@vueuse/core'
import MainContent from '@/components/MainContent.vue'
import MenuHeader from '@/components/MenuHeader.vue'
import SideBar from '@/components/SideBar.vue'

const isNarrow = useMediaQuery('(max-width: 700px)')
const drawerOpen = ref(false)

watch(isNarrow, (narrow) => {
  if (!narrow) drawerOpen.value = false
})
</script>

<style scoped lang="scss">
.weimo-me {
  height: 100%;
  display: grid;
  grid-template-columns: 260px 1fr;
  grid-template-rows: auto 1fr;
  grid-template-areas:
    'header header'
    'sidebar main';
  gap: 1.25rem;
  transition:
    grid-template-columns var(--duration-app-slow) var(--ease-app),
    gap var(--duration-app-slow) var(--ease-app);
}

.sidebar-wrap {
  grid-area: sidebar;
  min-height: 0;
  overflow: hidden;
}

.main-wrap {
  grid-area: main;
  min-height: 0;
}

.drawer-backdrop {
  display: none;
}

@media (max-width: 700px) {
  .weimo-me--narrow :deep(.header) {
    position: relative;
    z-index: 55;
  }

  .weimo-me--narrow {
    grid-template-columns: 1fr;
    grid-template-rows: auto 1fr;
    grid-template-areas:
      'header'
      'main';
    column-gap: 0;
  }

  .weimo-me--narrow .sidebar-wrap {
    grid-area: unset;
    position: fixed;
    top: 0;
    left: 0;
    bottom: 0;
    width: min(280px, 86vw);
    z-index: 50;
    padding-top: 4.5rem;
    padding-left: 0.75rem;
    padding-right: 0.75rem;
    padding-bottom: 0.75rem;
    pointer-events: none;
    transform: translateX(-100%);
    transition: transform var(--duration-app-slow) var(--ease-app);
  }

  .weimo-me--narrow .sidebar-wrap--open {
    pointer-events: auto;
    transform: translateX(0);
  }

  .drawer-backdrop {
    display: block;
    position: fixed;
    inset: 0;
    z-index: 40;
    background: rgba(0, 0, 0, 0.35);
    animation: backdrop-in var(--duration-app-slow) var(--ease-app);
  }
}

@keyframes backdrop-in {
  from {
    opacity: 0;
  }
  to {
    opacity: 1;
  }
}

@media (prefers-reduced-motion: reduce) {
  .weimo-me--narrow .sidebar-wrap {
    transition: none;
  }
}
</style>
