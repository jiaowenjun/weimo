<script setup lang="ts">
import { RouterView } from 'vue-router'
import AppNaiveProvider from '@/components/app/AppNaiveProvider.vue'
</script>

<template>
  <AppNaiveProvider>
    <RouterView />
  </AppNaiveProvider>
</template>
