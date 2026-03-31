"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";

import { useSessionStore } from "@/features/auth/store/session.store";

export function useAuthGuard() {
  const router = useRouter();
  const hydrated = useSessionStore((state) => state.hydrated);
  const accessToken = useSessionStore((state) => state.accessToken);

  useEffect(() => {
    if (hydrated && !accessToken) {
      router.replace("/");
    }
  }, [hydrated, accessToken, router]);

  return {
    hydrated,
    isAuthenticated: Boolean(accessToken),
  };
}
