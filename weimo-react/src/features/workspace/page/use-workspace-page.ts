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
    layout.handleHeatmapDateSelect(
      date,
      filters.handleDateModeChange as (mode: "day") => void,
      filters.setDateValue,
    );
  }

  return {
    auth: {
      hydrated: auth.hydrated,
      isAuthenticated: auth.isAuthenticated,
      me: auth.me,
      userLoading: auth.userLoading,
    },
    filters: {
      selectedTag: filters.selectedTag,
      searchDraft: filters.searchDraft,
      searchTerm: filters.searchTerm,
      dateMode: filters.dateMode,
      dateValue: filters.dateValue,
      dateLabel: filters.dateLabel,
      activeHeatmapDate: filters.activeHeatmapDate,
      hasDateFilter: filters.hasDateFilter,
    },
    layout: {
      showDesktopSidebar: layout.showDesktopSidebar,
      sidebarOpen: layout.sidebarOpen,
      contentBottomStyle: layout.contentBottomStyle,
    },
    composer: {
      dialogOpen: layout.composerDialogOpen,
      draftMarkdown: layout.composerDraftMarkdown,
      hasDraft: layout.hasComposerDraft,
      expanded: layout.composerExpanded,
      tags: layout.composerTags,
      saving: layout.composerSaving,
      editorRef: layout.composerEditorRef,
    },
    memos: {
      listQuery: memos.memoListQuery,
      visible: memos.visibleMemos,
    },
    actions: {
      setSelectedTag: filters.setSelectedTag,
      setSearchDraft: filters.setSearchDraft,
      setDateValue: filters.setDateValue,
      setDesktopSidebarCollapsed: layout.setDesktopSidebarCollapsed,
      setSidebarOpen: layout.setSidebarOpen,
      setComposerDialogOpen: layout.setComposerDialogOpen,
      setComposerDraftMarkdown: layout.setComposerDraftMarkdown,
      handleComposerExpandedChange: layout.handleComposerExpandedChange,
      handleComposerSave: layout.handleComposerSave,
      handleComposerSaveFromEditor: layout.handleComposerSaveFromEditor,
      handleComposerAddTag: layout.handleComposerAddTag,
      handleComposerReplaceTag: layout.handleComposerReplaceTag,
      handleDateModeChange: filters.handleDateModeChange,
      handleHeatmapDateSelect,
      handleOpenSidebar: layout.handleOpenSidebar,
      handleOpenComposer: layout.handleOpenComposer,
      clearSearch: filters.clearSearch,
      clearDateFilter: filters.clearDateFilter,
      clearTagFilter: filters.clearTagFilter,
      loadMore: memos.loadMore,
      retryLoadMore: memos.retryLoadMore,
    },
  };
}
