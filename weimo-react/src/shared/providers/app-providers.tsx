"use client";

import { QueryClientProvider } from "@tanstack/react-query";
import { LazyMotion, MotionConfig, domAnimation } from "framer-motion";
import { useEffect, useState } from "react";
import { Toaster } from "sonner";

import { useResolvedTheme } from "@/features/preferences/hooks/use-resolved-theme";
import { useSessionStore } from "@/features/auth/store/session.store";
import { createQueryClient } from "@/infra/query/create-query-client";

function ThemeSync() {
  const resolvedTheme = useResolvedTheme();

  useEffect(() => {
    const root = document.documentElement;
    root.classList.remove("light", "dark");
    root.classList.add(resolvedTheme);
  }, [resolvedTheme]);

  return null;
}

function EnsureHydrated() {
  const hydrated = useSessionStore((state) => state.hydrated);
  const setHydrated = useSessionStore((state) => state.setHydrated);

  useEffect(() => {
    if (!hydrated) {
      setHydrated(true);
    }
  }, [hydrated, setHydrated]);

  return null;
}

export function AppProviders({ children }: { children: React.ReactNode }) {
  const [queryClient] = useState(() => createQueryClient());

  return (
    <QueryClientProvider client={queryClient}>
      <LazyMotion features={domAnimation}>
        <MotionConfig reducedMotion="user">
          <EnsureHydrated />
          <ThemeSync />
          {children}
          <Toaster
            richColors
            position="top-center"
            toastOptions={{
              classNames: {
                toast: "!rounded-[1.25rem] !border-border !bg-panel !text-foreground",
              },
            }}
          />
        </MotionConfig>
      </LazyMotion>
    </QueryClientProvider>
  );
}
