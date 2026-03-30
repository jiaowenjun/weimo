"use client";

import { useAuthGuard } from "@/features/auth/hooks/use-auth-guard";
import { useCurrentUserQuery } from "@/features/auth/query/use-current-user-query";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";

export function useWorkspaceAuth() {
  const { hydrated, isAuthenticated } = useAuthGuard("/me");
  const enabled = hydrated && isAuthenticated;
  const { data: me, isLoading: userLoading } = useCurrentUserQuery(enabled);
  const { data: tagTree } = useTagTreeQuery(enabled);

  return {
    hydrated,
    isAuthenticated,
    enabled,
    me,
    userLoading,
    tagTree,
  };
}
