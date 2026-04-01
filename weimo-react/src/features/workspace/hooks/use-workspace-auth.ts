"use client";

import { useAuthGuard } from "@/features/auth/hooks/use-auth-guard";
import { useCurrentUserQuery } from "@/features/auth/query/use-current-user-query";

export function useWorkspaceAuth() {
  const { hydrated, isAuthenticated } = useAuthGuard();
  const enabled = hydrated && isAuthenticated;
  const { data: me, isLoading: userLoading } = useCurrentUserQuery(enabled);

  return {
    hydrated,
    isAuthenticated,
    enabled,
    me,
    userLoading,
  };
}
