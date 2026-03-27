"use client";

import { create } from "zustand";
import { createJSONStorage, persist } from "zustand/middleware";

import type { MemoDateFilter } from "@/features/workspace/model/workspace.types";

export type MemoDateFilterMode = MemoDateFilter["kind"];

interface WorkspaceFilterState {
  selectedTag: string;
  searchDraft: string;
  dateMode: MemoDateFilterMode;
  dateValue: string;
  setSelectedTag: (tag: string) => void;
  setSearchDraft: (value: string) => void;
  setDateFilter: (mode: MemoDateFilterMode, value: string) => void;
  setDateMode: (mode: MemoDateFilterMode) => void;
  setDateValue: (value: string) => void;
  resetFilters: () => void;
}

const defaultState = {
  selectedTag: "",
  searchDraft: "",
  dateMode: "day" as const,
  dateValue: "",
};

export const useWorkspaceFilterStore = create<WorkspaceFilterState>()(
  persist(
    (set) => ({
      ...defaultState,
      setSelectedTag: (selectedTag) => set({ selectedTag }),
      setSearchDraft: (searchDraft) => set({ searchDraft }),
      setDateFilter: (dateMode, dateValue) => set({ dateMode, dateValue }),
      setDateMode: (dateMode) => set({ dateMode }),
      setDateValue: (dateValue) => set({ dateValue }),
      resetFilters: () => set(defaultState),
    }),
    {
      name: "weimo-react.workspace.filters",
      storage: createJSONStorage(() => localStorage),
      partialize: (state) => ({
        selectedTag: state.selectedTag,
        searchDraft: state.searchDraft,
        dateMode: state.dateMode,
        dateValue: state.dateValue,
      }),
    },
  ),
);
