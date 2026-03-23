import { ref } from 'vue'
import { defineStore } from 'pinia'
import type { Tag, TagTree } from '@/types/tag'

// 管理标签树和选中标签
const useTreeStore = defineStore('tree', () => {
  // 用户选中的标签
  const selectedTag = ref<Tag>('')

  // 设置选中的标签
  const setSelectedTag = (tag: Tag) => {
    selectedTag.value = tag
  }

  // 当前标签树
  const tagTree = ref<TagTree | null>(null)

  // 设置标签树
  const setTagTree = (tree: TagTree | null) => {
    tagTree.value = tree
  }

  // 根据路径获取节点
  const getNodeByPath = (path: string): TagTree | null => {
    if (!tagTree.value) {
      return null
    }

    const tree = tagTree.value!

    // 移除前导的 '#' 符号
    const normalizedPath = path.startsWith('#') ? path.slice(1) : path

    if (normalizedPath === '') {
      // 如果路径为空或仅为 '#', 返回根节点
      return tree
    }

    // 解析标签路径
    const parts = normalizedPath.split('/')

    // 从根节点开始遍历路径
    let currentNode: TagTree = tree

    for (const part of parts) {
      const foundNode: TagTree | undefined = currentNode.children.find(
        (node) => node.tag.split('/').pop() === part,
      )

      if (!foundNode) {
        // 如果找不到路径的节点，返回 null
        return null
      }

      currentNode = foundNode
    }

    return currentNode
  }

  return { selectedTag, setSelectedTag, tagTree, setTagTree, getNodeByPath }
})

export default useTreeStore
