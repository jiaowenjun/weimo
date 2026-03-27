"use client";

import { useSessionStore } from "@/features/auth/store/session.store";

export function useAuthSession() {
  const hydrated = useSessionStore((state) => state.hydrated);
  const accessToken = useSessionStore((state) => state.accessToken);

  return {
    hydrated,
    accessToken,
    isAuthenticated: Boolean(accessToken),
  };
}
