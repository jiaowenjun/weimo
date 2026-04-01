"use client";

import { useQuery } from "@tanstack/react-query";

import { getCurrentUser } from "@/features/auth/api/auth.service";
import { useAuthQueryEnabled } from "@/features/auth/hooks/use-auth-query-enabled";
import { authKeys } from "@/features/auth/query/auth.keys";

export function useCurrentUserQuery(enabled = true) {
  const queryEnabled = useAuthQueryEnabled(enabled);

  return useQuery({
    queryKey: authKeys.currentUser(),
    queryFn: getCurrentUser,
    enabled: queryEnabled,
  });
}
