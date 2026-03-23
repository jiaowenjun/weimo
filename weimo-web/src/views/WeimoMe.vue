<template>
  <div class="weimo-me">
    <MenuHeader />
    <SideBar />
    <MainContent />
  </div>
</template>

<script setup lang="ts">
import MainContent from '@/components/MainContent.vue'
import MenuHeader from '@/components/MenuHeader.vue'
import SideBar from '@/components/SideBar.vue'
</script>

<style scoped lang="scss">
.weimo-me {
  height: 100%;

  display: grid;
  grid-template-columns: 260px 1fr;
  grid-template-rows: 2rem 1fr;
  grid-template-areas:
    'header header'
    'sidebar main';
  gap: 1rem;

  transition:
    grid-template-columns 0.3s ease-in-out,
    column-gap 0.3s ease-in-out;
}

@media (max-width: 700px) {
  .weimo-me {
    grid-template-columns: 0 1fr;
    column-gap: 0;
  }
}
</style>
