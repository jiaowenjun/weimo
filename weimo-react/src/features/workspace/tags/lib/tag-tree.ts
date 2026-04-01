import type { TagTree } from "@/features/workspace/model/workspace.types";

export function resolveTagLabel(node: TagTree) {
  return node.label || node.tag.split("/").at(-1) || node.tag || "未命名";
}

export function containsTagInTree(node: TagTree, selectedTag: string): boolean {
  if (!selectedTag) {
    return false;
  }

  if (node.tag === selectedTag) {
    return true;
  }

  return node.children.some((child) => containsTagInTree(child, selectedTag));
}

export function flattenTagTree(nodes: TagTree[]): TagTree[] {
  const result: TagTree[] = [];

  for (const node of nodes) {
    result.push(node);
    if (node.children.length > 0) {
      result.push(...flattenTagTree(node.children));
    }
  }

  return result;
}
