"use client";

import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

import type { ThemePreference } from "@/lib/types";

interface UiState {
  selectedTag: string;
  sidebarOpen: boolean;
  theme: ThemePreference;
  setSelectedTag: (tag: string) => void;
  setSidebarOpen: (open: boolean) => void;
  setTheme: (theme: ThemePreference) => void;
}

export const useUiStore = create<UiState>()(
  persist(
    (set) => ({
      selectedTag: "",
      sidebarOpen: false,
      theme: "system",
      setSelectedTag: (tag) => set({ selectedTag: tag }),
      setSidebarOpen: (sidebarOpen) => set({ sidebarOpen }),
      setTheme: (theme) => set({ theme }),
    }),
    {
      name: "weimo-react.ui",
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        selectedTag: state.selectedTag,
        theme: state.theme,
      }),
    },
  ),
);
