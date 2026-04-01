import type { QueryClient } from "@tanstack/react-query";

import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";

interface WorkspaceInvalidationScope {
  memos?: boolean;
  stats?: boolean;
  tagTree?: boolean;
}

export function invalidateWorkspace(
  queryClient: QueryClient,
  {
    memos = true,
    stats = true,
    tagTree = true,
  }: WorkspaceInvalidationScope = {},
) {
  if (stats) {
    queryClient.invalidateQueries({ queryKey: workspaceKeys.stats() });
  }

  if (tagTree) {
    queryClient.invalidateQueries({ queryKey: workspaceKeys.tagTree() });
  }

  if (memos) {
    queryClient.invalidateQueries({ queryKey: memoKeys.all });
  }
}
