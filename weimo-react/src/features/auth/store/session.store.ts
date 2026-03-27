"use client";

import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

interface SessionState {
  accessToken: string | null;
  hydrated: boolean;
  setSession: (token: string) => void;
  setAccessToken: (token: string) => void;
  clearSession: () => void;
  clearAuth: () => void;
  setHydrated: (hydrated: boolean) => void;
}

export const useSessionStore = create<SessionState>()(
  persist(
    (set) => ({
      accessToken: null,
      hydrated: false,
      setSession: (accessToken) => set({ accessToken }),
      setAccessToken: (accessToken) => set({ accessToken }),
      clearSession: () => set({ accessToken: null }),
      clearAuth: () => set({ accessToken: null }),
      setHydrated: (hydrated) => set({ hydrated }),
    }),
    {
      name: "weimo-react.auth",
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({ accessToken: state.accessToken }),
      onRehydrateStorage: () => (state) => {
        state?.setHydrated(true);
      },
    },
  ),
);
