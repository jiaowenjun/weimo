"use client";

import { useQuery } from "@tanstack/react-query";

import { useAuthQueryEnabled } from "@/features/auth/hooks/use-auth-query-enabled";
import { getWorkspaceStats } from "@/features/workspace/stats/api/stats.service";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";

export function useWorkspaceStatsQuery(enabled = true) {
  const queryEnabled = useAuthQueryEnabled(enabled);

  return useQuery({
    queryKey: workspaceKeys.stats(),
    queryFn: getWorkspaceStats,
    enabled: queryEnabled,
  });
}
