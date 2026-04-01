"use client";

import { useQuery } from "@tanstack/react-query";

import { useAuthQueryEnabled } from "@/features/auth/hooks/use-auth-query-enabled";
import { getTagTree } from "@/features/workspace/tags/api/tag.service";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";

export function useTagTreeQuery(enabled = true) {
  const queryEnabled = useAuthQueryEnabled(enabled);

  return useQuery({
    queryKey: workspaceKeys.tagTree(),
    queryFn: getTagTree,
    enabled: queryEnabled,
  });
}
