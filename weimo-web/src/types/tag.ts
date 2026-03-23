/**
 * 标签类型
 * Tag 类型定义，表示标签的字符串类型
 */
export type Tag = string

/**
 * 标签树节点接口
 * 定义了标签树节点的基本结构
 */
export interface TagTree {
  tag: Tag // 标签
  children: TagTree[] // 子节点数组，存储该节点的所有子标签
}
