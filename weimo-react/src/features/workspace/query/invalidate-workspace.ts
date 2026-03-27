import type { QueryClient } from "@tanstack/react-query";

import { memoKeys } from "@/features/workspace/memos/query/memo.keys";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";

export function invalidateWorkspace(queryClient: QueryClient) {
  queryClient.invalidateQueries({ queryKey: workspaceKeys.stats() });
  queryClient.invalidateQueries({ queryKey: workspaceKeys.tagTree() });
  queryClient.invalidateQueries({ queryKey: memoKeys.all });
}
