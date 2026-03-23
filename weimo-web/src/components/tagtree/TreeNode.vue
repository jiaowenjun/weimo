<template>
  <div class="tree-node" :id="node.tag">
    <TreeItem
      :node="node"
      :is-selected="isSelected"
      :is-expanded="isExpanded"
      @clickIcon="toggleExpanded"
      @clickLabel="selectTag"
    />
    <div class="children" :class="{ 'is-expanded': isExpanded }" v-if="hasChildren">
      <TreeNode v-for="child in node.children" :key="child.tag" :node="child" />
    </div>
  </div>
</template>

<script setup lang="ts">
import { ref, watch, computed } from 'vue'
import type { Tag, TagTree } from '@/types/tag'
import useTreeStore from '@/stores/tree'
import TreeItem from './TreeItem.vue'

const treeStore = useTreeStore()

// 树节点
const props = defineProps<{
  node: TagTree
}>()

// 节点属性：是否有子节点
const hasChildren = props.node.children.length > 0

// 节点状态：是否展开
const isExpanded = ref(false)

// 节点状态：是否选中
const isSelected = computed(() => treeStore.selectedTag === props.node.tag)

// 切换节点展开状态
const toggleExpanded = () => {
  if (hasChildren) {
    isExpanded.value = !isExpanded.value
  }
}

// 选中当前节点
const selectTag = () => {
  // 切换展开状态
  toggleExpanded()
  // 更新选中节点
  treeStore.setSelectedTag(props.node.tag)
}

// 判断当前节点是否是祖先节点
const isAncestorOf = (tag: Tag) => {
  return tag.startsWith(props.node.tag) && tag !== props.node.tag
}

// 自动展开选中节点的祖先节点
watch(
  () => treeStore.selectedTag,
  (newVal: string) => {
    if (isAncestorOf(newVal)) {
      isExpanded.value = true
    }
  },
)
</script>

<style scoped lang="scss">
// 缩进宽度
$indent-margin: 0.5rem;
$indent-padding: 1.5rem;
// 图标宽度
$icon-size: 1rem;

// 树节点
.tree-node {
  // 节点行
  .item {
    border-radius: 0.5rem;

    display: flex;
    align-items: center;

    &:hover {
      background-color: var(--color-bg-tag-hover);
    }

    &.is-selected {
      background-color: var(--color-bg-tag-selected);
    }

    // 左侧图标
    .icon {
      // 图标宽度
      flex: 0 0 $icon-size;
      text-align: center;
    }

    // 有子节点图标
    .icon.has-children {
      cursor: pointer;
    }

    // 中间标签
    .label {
      flex: 1;
      cursor: pointer;

      text-wrap: nowrap;
      text-overflow: ellipsis;
    }

    // 右侧菜单
    .menu {
      display: flex;
      align-items: center;
      gap: 0.5rem;

      // 默认隐藏
      opacity: 1;
      transition: opacity 0.3s ease-in-out;

      .count {
        font-style: italic;
      }

      .more-menu {
        cursor: pointer;
      }
    }

    // 鼠标悬停时显示右侧菜单
    &:hover {
      .menu {
        opacity: 1;
      }
    }
  }

  // 子节点
  .children {
    border-left: 1px solid var(--color-border-line);

    // 缩进
    margin-left: $indent-margin;
    padding-left: $indent-padding;

    // 默认隐藏
    height: 0;
    overflow: hidden;

    // 展开动画
    interpolate-size: allow-keywords;
    transition: height 0.3s ease-in-out;

    // 展开时显示
    &.is-expanded {
      height: auto;
    }
  }
}
</style>
