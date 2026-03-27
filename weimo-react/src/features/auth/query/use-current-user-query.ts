"use client";

import { useQuery } from "@tanstack/react-query";

import { getCurrentUser } from "@/features/auth/api/auth.service";
import { authKeys } from "@/features/auth/query/auth.keys";
import { useSessionStore } from "@/features/auth/store/session.store";

export function useCurrentUserQuery(enabled = true) {
  const token = useSessionStore((state) => state.accessToken);
  const hydrated = useSessionStore((state) => state.hydrated);

  return useQuery({
    queryKey: authKeys.currentUser(),
    queryFn: getCurrentUser,
    enabled: enabled && hydrated && Boolean(token),
  });
}
