"use client";

import { create } from "zustand";

interface WorkspaceUiState {
  sidebarOpen: boolean;
  desktopSidebarCollapsed: boolean;
  composerDialogOpen: boolean;
  setSidebarOpen: (open: boolean) => void;
  setDesktopSidebarCollapsed: (collapsed: boolean) => void;
  setComposerDialogOpen: (open: boolean) => void;
}

export const useWorkspaceUiStore = create<WorkspaceUiState>()((set) => ({
  sidebarOpen: false,
  desktopSidebarCollapsed: false,
  composerDialogOpen: false,
  setSidebarOpen: (sidebarOpen) => set({ sidebarOpen }),
  setDesktopSidebarCollapsed: (desktopSidebarCollapsed) =>
    set({ desktopSidebarCollapsed }),
  setComposerDialogOpen: (composerDialogOpen) => set({ composerDialogOpen }),
}));
