"use client";

import { useEffect, useState } from "react";

import { useMemoComposer } from "@/features/workspace/memos/hooks/use-memo-composer";
import { useWorkspaceUiStore } from "@/features/workspace/store/ui.store";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";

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

  const { isWide, supportsHover, prefersTouchSurface } = useDeviceCapabilities();

  const isCompactWorkspace = !isWide;
  const showDesktopSidebar = isWide && !desktopSidebarCollapsed;

  const [composerDraftMarkdown, setComposerDraftMarkdown] = useState("");
  const hasComposerDraft = composerDraftMarkdown.trim().length > 0;
  const composer = useMemoComposer({
    initialExpanded: true,
    onSaveSuccess: () => setComposerDialogOpen(false),
    draftMarkdown: composerDraftMarkdown,
    overlayOpen: composerDialogOpen,
  });

  const contentBottomStyle = isCompactWorkspace
    ? { paddingBottom: COMPACT_WORKSPACE_BOTTOM_PADDING }
    : undefined;

  useEffect(() => {
    if (isWide && sidebarOpen) {
      setSidebarOpen(false);
    }
  }, [isWide, setSidebarOpen, sidebarOpen]);

  function handleHeatmapDateSelect(
    date: string,
    setDateMode: (mode: "day") => void,
    setDateValue: (value: string) => void,
  ) {
    setDateMode("day");
    setDateValue(date);
    if (isCompactWorkspace) {
      setSidebarOpen(false);
    }
  }

  function handleOpenSidebar() {
    if (isCompactWorkspace) {
      setSidebarOpen(true);
      return;
    }
    setDesktopSidebarCollapsed(false);
  }

  function handleOpenComposer() {
    setComposerDialogOpen(true);
  }

  return {
    isWide,
    isCompactWorkspace,
    supportsHover,
    prefersTouchSurface,
    showDesktopSidebar,
    sidebarOpen,
    composerDialogOpen,
    composerDraftMarkdown,
    hasComposerDraft,
    composerExpanded: composer.isExpanded,
    composerTags: composer.composerTags,
    composerSaving: composer.saving,
    composerEditorRef: composer.editorRef,
    contentBottomStyle,
    setDesktopSidebarCollapsed,
    setSidebarOpen,
    setComposerDialogOpen,
    setComposerDraftMarkdown,
    handleComposerExpandedChange: composer.handleExpandedChange,
    handleComposerSave: composer.handleSave,
    handleComposerSaveFromEditor: composer.handleSaveFromEditor,
    handleComposerAddTag: composer.handleAddTag,
    handleComposerReplaceTag: composer.handleReplaceTag,
    handleHeatmapDateSelect,
    handleOpenSidebar,
    handleOpenComposer,
  };
}
