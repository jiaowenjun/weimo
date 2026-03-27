export const workspaceKeys = {
  all: ["workspace"] as const,
  stats: () => [...workspaceKeys.all, "stats"] as const,
  tagTree: () => [...workspaceKeys.all, "tag-tree"] as const,
};
