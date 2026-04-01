"use client";

import { useSessionStore } from "@/features/auth/store/session.store";

export function useAuthQueryEnabled(enabled = true) {
  const hydrated = useSessionStore((state) => state.hydrated);
  const hasAccessToken = useSessionStore((state) => Boolean(state.accessToken));

  return enabled && hydrated && hasAccessToken;
}
