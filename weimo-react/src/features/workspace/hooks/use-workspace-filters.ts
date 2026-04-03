"use client";

import { useMemo } from "react";

import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import type { MemoSearchQuery } from "@/features/workspace/model/workspace.types";
import { useDebouncedValue } from "@/shared/hooks/use-debounced-value";
import {
  adaptMemoDateInputValue,
  buildMemoDateFilter,
  formatMemoDateFilterLabel,
  getMemoDateFilterDay,
} from "@/features/workspace/filters/lib/date-filter";
import type { MemoDateFilterMode } from "@/features/workspace/store/filter.store";

export function useWorkspaceFilters() {
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const searchDraft = useWorkspaceFilterStore((state) => state.searchDraft);
  const setSearchDraft = useWorkspaceFilterStore((state) => state.setSearchDraft);
  const dateMode = useWorkspaceFilterStore((state) => state.dateMode);
  const setDateMode = useWorkspaceFilterStore((state) => state.setDateMode);
  const dateValue = useWorkspaceFilterStore((state) => state.dateValue);
  const setDateValue = useWorkspaceFilterStore((state) => state.setDateValue);

  const searchTerm = useDebouncedValue(searchDraft.trim(), 120);

  const dateFilter = useMemo(
    () => buildMemoDateFilter(dateMode, dateValue),
    [dateMode, dateValue],
  );
  const dateLabel = useMemo(() => formatMemoDateFilterLabel(dateFilter), [dateFilter]);
  const activeHeatmapDate = useMemo(() => getMemoDateFilterDay(dateFilter), [dateFilter]);
  const hasDateFilter = Boolean(dateFilter);

  const memoSearch = useMemo<MemoSearchQuery>(
    () => ({
      ...(selectedTag ? { tag: selectedTag } : {}),
      ...(dateFilter ? { created_at: dateFilter } : {}),
      ...(searchTerm ? { text: { contains: searchTerm } } : {}),
    }),
    [dateFilter, searchTerm, selectedTag],
  );

  function handleDateModeChange(nextMode: MemoDateFilterMode) {
    setDateMode(nextMode);
    setDateValue(adaptMemoDateInputValue(dateValue, nextMode));
  }

  return {
    selectedTag,
    searchDraft,
    searchTerm,
    dateMode,
    dateValue,
    dateLabel,
    activeHeatmapDate,
    hasDateFilter,
    memoSearch,
    setSelectedTag,
    setSearchDraft,
    setDateValue,
    handleDateModeChange,
    clearSearch: () => setSearchDraft(""),
    clearDateFilter: () => setDateValue(""),
    clearTagFilter: () => setSelectedTag(""),
  };
}
