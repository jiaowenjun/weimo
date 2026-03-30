"use client";

import { useEffect, useState } from "react";

import { useWorkspaceUiStore } from "@/features/workspace/store/ui.store";
import { useMediaQuery } from "@/shared/hooks/use-media-query";
import { useScrollCollapse } from "@/shared/hooks/use-scroll-collapse";

const COMPACT_WORKSPACE_MEDIA_QUERY = "(max-width: 767px)";
const COMPACT_WORKSPACE_BOTTOM_PADDING = "calc(env(safe-area-inset-bottom, 0px) + 1.5rem)";

export function useWorkspaceLayout() {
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

  const isCompactWorkspace = useMediaQuery(COMPACT_WORKSPACE_MEDIA_QUERY);
  const isMobile = isCompactWorkspace;
  const showDesktopSidebar = !desktopSidebarCollapsed;

  const [composerExpanded, setComposerExpanded] = useState(false);
  const [composerIsEmpty, setComposerIsEmpty] = useState(true);
  const [composerDraftMarkdown, setComposerDraftMarkdown] = useState("");
  const hasComposerDraft = composerDraftMarkdown.trim().length > 0;

  const contentBottomStyle = isCompactWorkspace
    ? { paddingBottom: COMPACT_WORKSPACE_BOTTOM_PADDING }
    : undefined;

  useScrollCollapse({
    disabled: isCompactWorkspace,
    expanded: composerExpanded,
    canCollapse: composerIsEmpty,
    onCollapse: () => setComposerExpanded(false),
  });

  useEffect(() => {
    if (!isCompactWorkspace && sidebarOpen) {
      setSidebarOpen(false);
    }
  }, [isCompactWorkspace, setSidebarOpen, sidebarOpen]);

  useEffect(() => {
    if (!isCompactWorkspace && composerDialogOpen) {
      setComposerDialogOpen(false);
    }
  }, [composerDialogOpen, isCompactWorkspace, setComposerDialogOpen]);

  function handleHeatmapDateSelect(
    date: string,
    setDateMode: (mode: "day") => void,
    setDateValue: (value: string) => void,
  ) {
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
    setDesktopSidebarCollapsed,
    setSidebarOpen,
    setComposerDialogOpen,
    setComposerExpanded,
    setComposerIsEmpty,
    setComposerDraftMarkdown,
    handleHeatmapDateSelect,
    handleOpenSidebar,
    handleOpenComposer,
  };
}
