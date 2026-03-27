"use client";

import { useQuery } from "@tanstack/react-query";

import { useSessionStore } from "@/features/auth/store/session.store";
import { getTagTree } from "@/features/workspace/tags/api/tag.service";
import { workspaceKeys } from "@/features/workspace/query/workspace.keys";

export function useTagTreeQuery(enabled = true) {
  const token = useSessionStore((state) => state.accessToken);
  const hydrated = useSessionStore((state) => state.hydrated);

  return useQuery({
    queryKey: workspaceKeys.tagTree(),
    queryFn: getTagTree,
    enabled: enabled && hydrated && Boolean(token),
  });
}
