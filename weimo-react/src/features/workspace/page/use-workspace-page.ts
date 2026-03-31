"use client";

import { useWorkspaceAuth } from "@/features/workspace/hooks/use-workspace-auth";
import { useWorkspaceFilters } from "@/features/workspace/hooks/use-workspace-filters";
import { useWorkspaceMemos } from "@/features/workspace/hooks/use-workspace-memos";
import { useWorkspaceLayout } from "@/features/workspace/hooks/use-workspace-layout";

export function useWorkspacePage() {
  const auth = useWorkspaceAuth();
  const filters = useWorkspaceFilters();
  const memos = useWorkspaceMemos(filters.memoSearch, auth.enabled);
  const layout = useWorkspaceLayout();

  function handleHeatmapDateSelect(date: string) {
    layout.handleHeatmapDateSelect(date, filters.handleDateModeChange as (mode: "day") => void, filters.setDateValue);
  }

  return {
    hydrated: auth.hydrated,
    isAuthenticated: auth.isAuthenticated,
    me: auth.me,
    userLoading: auth.userLoading,
    tagTree: auth.tagTree,
    selectedTag: filters.selectedTag,
    searchDraft: filters.searchDraft,
    searchTerm: filters.searchTerm,
    dateMode: filters.dateMode,
    dateValue: filters.dateValue,
    dateLabel: filters.dateLabel,
    activeHeatmapDate: filters.activeHeatmapDate,
    isWide: layout.isWide,
    isCompactWorkspace: layout.isCompactWorkspace,
    supportsHover: layout.supportsHover,
    prefersTouchSurface: layout.prefersTouchSurface,
    showDesktopSidebar: layout.showDesktopSidebar,
    sidebarOpen: layout.sidebarOpen,
    composerDialogOpen: layout.composerDialogOpen,
    composerExpanded: layout.composerExpanded,
    composerIsEmpty: layout.composerIsEmpty,
    composerDraftMarkdown: layout.composerDraftMarkdown,
    hasComposerDraft: layout.hasComposerDraft,
    contentBottomStyle: layout.contentBottomStyle,
    memoListQuery: memos.memoListQuery,
    visibleMemos: memos.visibleMemos,
    setSelectedTag: filters.setSelectedTag,
    setSearchDraft: filters.setSearchDraft,
    setDateValue: filters.setDateValue,
    setDesktopSidebarCollapsed: layout.setDesktopSidebarCollapsed,
    setSidebarOpen: layout.setSidebarOpen,
    setComposerDialogOpen: layout.setComposerDialogOpen,
    setComposerExpanded: layout.setComposerExpanded,
    setComposerIsEmpty: layout.setComposerIsEmpty,
    setComposerDraftMarkdown: layout.setComposerDraftMarkdown,
    handleDateModeChange: filters.handleDateModeChange,
    handleHeatmapDateSelect,
    handleOpenSidebar: layout.handleOpenSidebar,
    handleOpenComposer: layout.handleOpenComposer,
    clearSearch: filters.clearSearch,
    clearDateFilter: filters.clearDateFilter,
    clearTagFilter: filters.clearTagFilter,
    loadMore: memos.loadMore,
    retryLoadMore: memos.retryLoadMore,
  };
}
