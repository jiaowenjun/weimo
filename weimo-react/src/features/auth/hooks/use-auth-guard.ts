"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";

import { useSessionStore } from "@/features/auth/store/session.store";

export function useAuthGuard(redirectTo: string) {
  const router = useRouter();
  const hydrated = useSessionStore((state) => state.hydrated);
  const accessToken = useSessionStore((state) => state.accessToken);

  useEffect(() => {
    if (hydrated && !accessToken) {
      router.replace(`/login?redirect=${encodeURIComponent(redirectTo)}`);
    }
  }, [hydrated, accessToken, redirectTo, router]);

  return {
    hydrated,
    isAuthenticated: Boolean(accessToken),
  };
}
