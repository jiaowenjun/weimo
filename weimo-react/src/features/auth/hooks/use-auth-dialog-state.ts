"use client";

import { useState } from "react";

import type { AuthMode } from "@/features/auth/components/auth-dialog";

export function useAuthDialogState(initialMode: AuthMode | null = null) {
  const [mode, setMode] = useState<AuthMode | null>(initialMode);

  return {
    mode,
    setMode,
    close: () => setMode(null),
    openLogin: () => setMode("login"),
    openRegister: () => setMode("register"),
  };
}
