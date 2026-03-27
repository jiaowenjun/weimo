"use client";

import { useThemeStore } from "@/features/preferences/store/theme.store";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { useWorkspaceUiStore } from "@/features/workspace/store/ui.store";

interface LegacyUiState {
  selectedTag: string;
  desktopSidebarCollapsed: boolean;
  sidebarOpen: boolean;
  theme: "light" | "dark" | "system";
  setSelectedTag: (tag: string) => void;
  setDesktopSidebarCollapsed: (collapsed: boolean) => void;
  setSidebarOpen: (open: boolean) => void;
  setTheme: (theme: "light" | "dark" | "system") => void;
}

export function useUiStore<T>(selector: (state: LegacyUiState) => T) {
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const desktopSidebarCollapsed = useWorkspaceUiStore(
    (state) => state.desktopSidebarCollapsed,
  );
  const setDesktopSidebarCollapsed = useWorkspaceUiStore(
    (state) => state.setDesktopSidebarCollapsed,
  );
  const sidebarOpen = useWorkspaceUiStore((state) => state.sidebarOpen);
  const setSidebarOpen = useWorkspaceUiStore((state) => state.setSidebarOpen);
  const theme = useThemeStore((state) => state.theme);
  const setTheme = useThemeStore((state) => state.setTheme);

  return selector({
    selectedTag,
    desktopSidebarCollapsed,
    sidebarOpen,
    theme,
    setSelectedTag,
    setDesktopSidebarCollapsed,
    setSidebarOpen,
    setTheme,
  });
}
