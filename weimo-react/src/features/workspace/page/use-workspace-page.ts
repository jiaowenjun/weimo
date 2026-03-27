"use client";

import { startTransition, useEffect, useMemo, useState } from "react";

import { useAuthGuard } from "@/features/auth/hooks/use-auth-guard";
import { useCurrentUserQuery } from "@/features/auth/query/use-current-user-query";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import { useMemoInfiniteList } from "@/features/workspace/memos/query/use-memo-infinite-list";
import { useWorkspaceFilterStore } from "@/features/workspace/store/filter.store";
import { useWorkspaceUiStore } from "@/features/workspace/store/ui.store";
import type {
  Memo,
  MemoSearchPage,
  MemoSearchQuery,
} from "@/features/workspace/model/workspace.types";
import { useDebouncedValue } from "@/hooks/useDebouncedValue";
import { useInfiniteList } from "@/hooks/useInfiniteList";
import { useMediaQuery } from "@/hooks/useMediaQuery";
import { useScrollCollapse } from "@/hooks/useScrollCollapse";
import {
  adaptMemoDateInputValue,
  buildMemoDateFilter,
  formatMemoDateFilterLabel,
  getMemoDateFilterDay,
} from "@/lib/date-filter";
import { MEMO_PAGE_SIZE } from "@/lib/constants";

const COMPACT_WORKSPACE_MEDIA_QUERY = "(max-width: 768px)";
const MOBILE_SIDEBAR_MEDIA_QUERY = "(max-width: 1023px)";
const COMPACT_WORKSPACE_BOTTOM_PADDING = "calc(env(safe-area-inset-bottom, 0px) + 1.5rem)";

export function useWorkspacePage() {
  const { hydrated, isAuthenticated } = useAuthGuard("/me");
  const { data: me, isLoading: userLoading } = useCurrentUserQuery(
    hydrated && isAuthenticated,
  );
  const { data: tagTree } = useTagTreeQuery(hydrated && isAuthenticated);
  const selectedTag = useWorkspaceFilterStore((state) => state.selectedTag);
  const setSelectedTag = useWorkspaceFilterStore((state) => state.setSelectedTag);
  const searchDraft = useWorkspaceFilterStore((state) => state.searchDraft);
  const setSearchDraft = useWorkspaceFilterStore((state) => state.setSearchDraft);
  const dateMode = useWorkspaceFilterStore((state) => state.dateMode);
  const setDateMode = useWorkspaceFilterStore((state) => state.setDateMode);
  const dateValue = useWorkspaceFilterStore((state) => state.dateValue);
  const setDateValue = useWorkspaceFilterStore((state) => state.setDateValue);
  const desktopSidebarCollapsed = useWorkspaceUiStore(
    (state) => state.desktopSidebarCollapsed,
  );
  const setDesktopSidebarCollapsed = useWorkspaceUiStore(
    (state) => state.setDesktopSidebarCollapsed,
  );
  const sidebarOpen = useWorkspaceUiStore((state) => state.sidebarOpen);
  const setSidebarOpen = useWorkspaceUiStore((state) => state.setSidebarOpen);
  const composerDialogOpen = useWorkspaceUiStore((state) => state.composerDialogOpen);
  const setComposerDialogOpen = useWorkspaceUiStore(
    (state) => state.setComposerDialogOpen,
  );
  const isMobile = useMediaQuery(MOBILE_SIDEBAR_MEDIA_QUERY);
  const isCompactWorkspace = useMediaQuery(COMPACT_WORKSPACE_MEDIA_QUERY);
  const [composerExpanded, setComposerExpanded] = useState(false);
  const [composerIsEmpty, setComposerIsEmpty] = useState(true);
  const [composerDraftMarkdown, setComposerDraftMarkdown] = useState("");
  const searchTerm = useDebouncedValue(searchDraft.trim(), 120);
  const dateFilter = useMemo(
    () => buildMemoDateFilter(dateMode, dateValue),
    [dateMode, dateValue],
  );
  const dateLabel = useMemo(() => formatMemoDateFilterLabel(dateFilter), [dateFilter]);
  const activeHeatmapDate = useMemo(() => getMemoDateFilterDay(dateFilter), [dateFilter]);
  const memoSearch = useMemo<MemoSearchQuery>(
    () => ({
      ...(selectedTag ? { tag: selectedTag } : {}),
      ...(dateFilter ? { created_at: dateFilter } : {}),
      ...(searchTerm ? { text: { contains: searchTerm } } : {}),
    }),
    [dateFilter, searchTerm, selectedTag],
  );
  const memoListQuery = useMemoInfiniteList(
    memoSearch,
    MEMO_PAGE_SIZE,
    hydrated && isAuthenticated,
  );
  const visibleMemos = useInfiniteList<Memo, MemoSearchPage>(memoListQuery.data);
  const showDesktopSidebar = !desktopSidebarCollapsed;

  useScrollCollapse({
    disabled: isCompactWorkspace,
    expanded: composerExpanded,
    canCollapse: composerIsEmpty,
    onCollapse: () => setComposerExpanded(false),
  });

  useEffect(() => {
    if (!isMobile && sidebarOpen) {
      setSidebarOpen(false);
    }
  }, [isMobile, setSidebarOpen, sidebarOpen]);

  useEffect(() => {
    if (!isCompactWorkspace && composerDialogOpen) {
      setComposerDialogOpen(false);
    }
  }, [composerDialogOpen, isCompactWorkspace, setComposerDialogOpen]);

  const hasComposerDraft = composerDraftMarkdown.trim().length > 0;
  const contentBottomStyle = isCompactWorkspace
    ? {
        paddingBottom: COMPACT_WORKSPACE_BOTTOM_PADDING,
      }
    : undefined;

  function handleDateModeChange(nextMode: typeof dateMode) {
    setDateMode(nextMode);
    setDateValue(adaptMemoDateInputValue(dateValue, nextMode));
  }

  function handleHeatmapDateSelect(date: string) {
    setDateMode("day");
    setDateValue(date);

    if (isMobile) {
      setSidebarOpen(false);
    }
  }

  function handleOpenSidebar() {
    if (isMobile) {
      setSidebarOpen(true);
      return;
    }

    setDesktopSidebarCollapsed(false);
  }

  function handleOpenComposer() {
    if (isCompactWorkspace) {
      setComposerDialogOpen(true);
      return;
    }

    setComposerExpanded(true);
  }

  return {
    hydrated,
    isAuthenticated,
    me,
    userLoading,
    tagTree,
    selectedTag,
    searchDraft,
    searchTerm,
    dateMode,
    dateValue,
    dateLabel,
    activeHeatmapDate,
    isMobile,
    isCompactWorkspace,
    showDesktopSidebar,
    sidebarOpen,
    composerDialogOpen,
    composerExpanded,
    composerIsEmpty,
    composerDraftMarkdown,
    hasComposerDraft,
    contentBottomStyle,
    memoListQuery,
    visibleMemos,
    setSelectedTag,
    setSearchDraft,
    setDateValue,
    setDesktopSidebarCollapsed,
    setSidebarOpen,
    setComposerDialogOpen,
    setComposerExpanded,
    setComposerIsEmpty,
    setComposerDraftMarkdown,
    handleDateModeChange,
    handleHeatmapDateSelect,
    handleOpenSidebar,
    handleOpenComposer,
    clearSearch: () => setSearchDraft(""),
    clearDateFilter: () => setDateValue(""),
    clearTagFilter: () => setSelectedTag(""),
    loadMore: () => {
      if (
        memoListQuery.hasNextPage &&
        !memoListQuery.isFetchingNextPage &&
        !memoListQuery.isFetchNextPageError
      ) {
        startTransition(() => {
          void memoListQuery.fetchNextPage();
        });
      }
    },
    retryLoadMore: () => {
      startTransition(() => {
        void memoListQuery.fetchNextPage();
      });
    },
  };
}
