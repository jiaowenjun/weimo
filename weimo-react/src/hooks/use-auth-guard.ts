"use client";

import { useEffect } from "react";
import { useRouter } from "next/navigation";

import { useAuthStore } from "@/store/auth-store";

export function useAuthGuard(redirectTo: string) {
  const router = useRouter();
  const hydrated = useAuthStore((state) => state.hydrated);
  const accessToken = useAuthStore((state) => state.accessToken);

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
