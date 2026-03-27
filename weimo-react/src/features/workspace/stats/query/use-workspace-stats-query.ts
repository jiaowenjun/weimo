"use client";

import { useQuery } from "@tanstack/react-query";

import { useSessionStore } from "@/features/auth/store/session.store";
import { getWorkspaceStats } from "@/features/workspace/stats/api/stats.service";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";

export function useWorkspaceStatsQuery(enabled = true) {
  const token = useSessionStore((state) => state.accessToken);
  const hydrated = useSessionStore((state) => state.hydrated);

  return useQuery({
    queryKey: workspaceKeys.stats(),
    queryFn: getWorkspaceStats,
    enabled: enabled && hydrated && Boolean(token),
  });
}
