<template>
  <div class="main">
    <MemoCreator />
    <MemoList />
  </div>
</template>

<script setup lang="ts">
import MemoCreator from '@/components/memo/MemoCreator.vue'
import MemoList from '@/components/memo/MemoList.vue'
</script>

<style scoped lang="scss">
.main {
  grid-area: main;

  overflow: hidden;

  display: grid;
  grid-template-rows: auto minmax(0, 1fr);
  gap: 1rem;
}
</style>
