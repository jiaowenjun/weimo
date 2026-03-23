<template>
  <div class="md-preview" v-html="preview"></div>
</template>

<script setup lang="ts">
import { computed } from 'vue'
import MarkdownIt from 'markdown-it'
import { katex } from '@mdit/plugin-katex'
import 'katex/dist/katex.min.css'

const props = defineProps<{
  content: string
}>()

const md = new MarkdownIt({
  breaks: true,
}).use(katex)
const preview = computed(() => md.render(props.content))
</script>

<style scoped>
.md-preview :deep(h1) {
  font-size: 1.1em;
  font-weight: bold;
}
.md-preview :deep(h2, h3) {
  font-size: 1em;
  font-weight: bold;
}

.md-preview :deep(blockquote) {
  color: var(--color-text-quote);
  padding-left: 1em;
}

.md-preview :deep(p) {
  line-height: 1.5;
  margin-bottom: 0.5rem;
}

.md-preview :deep(pre) {
  margin-bottom: 0.5rem;
}

.md-preview :deep(ul) {
  margin-bottom: 0.5rem;
}

.md-preview :deep(li) {
  line-height: 1.5;
}

.md-preview :deep(pre) {
  padding: 10px;
  border-radius: 1rem;
  border: 1px solid var(--color-border-md-blk);
  /* 可滚动但隐藏滚动条 */
  overflow-x: auto;
  /* Firefox */
  scrollbar-width: none;
  /* IE and Edge */
  -ms-overflow-style: none;

  /* WebKit */
  &::-webkit-scrollbar {
    display: none;
  }
}

.md-preview :deep(.task-list-container) {
  list-style: none;
  padding-left: 0;
}

.md-preview :deep(strong) {
  font-weight: bold;
}

.md-preview :deep(table) {
  border-collapse: collapse;
  /* width: 100%; */
}

.md-preview :deep(th) {
  border: 1px solid var(--color-border-md-blk);
  font-weight: bold;
}

.md-preview :deep(td) {
  border: 1px solid var(--color-border-md-blk);
  padding: 0 0.5rem;
}

.md-preview :deep(em) {
  margin-right: 0.1em;
}

.md-preview :deep(img) {
  max-width: 100%;
  height: auto;
  display: block;
}
</style>
