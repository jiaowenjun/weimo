import { render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { WorkspacePageFeature } from "@/features/workspace/page/workspace-page-feature";

const useWorkspacePageMock = vi.fn();

vi.mock("@/features/workspace/page/use-workspace-page", () => ({
  useWorkspacePage: () => useWorkspacePageMock(),
}));

vi.mock("@/features/workspace/layout/workspace-layout", () => ({
  WorkspaceLayout: ({
    sidebar,
    header,
    content,
  }: {
    sidebar: React.ReactNode;
    header: React.ReactNode;
    content: React.ReactNode;
  }) => (
    <div>
      <div data-testid="workspace-sidebar-slot">{sidebar}</div>
      <div data-testid="workspace-header-slot">{header}</div>
      <div data-testid="workspace-content-slot">{content}</div>
    </div>
  ),
}));

vi.mock("@/features/workspace/sidebar/components/workspace-sidebar", () => ({
  WorkspaceSidebar: ({ userName }: { userName?: string }) => (
    <div>workspace-sidebar:{userName}</div>
  ),
}));

vi.mock("@/features/workspace/sidebar/components/workspace-sidebar-sheet", () => ({
  WorkspaceSidebarSheet: ({ open }: { open: boolean }) => (
    <div>workspace-sidebar-sheet:{String(open)}</div>
  ),
}));

vi.mock("@/features/workspace/filters/components/memo-filter-bar", () => ({
  MemoFilterBar: ({ showSidebarToggle }: { showSidebarToggle: boolean }) => (
    <div>memo-filter-bar:{String(showSidebarToggle)}</div>
  ),
}));

vi.mock("@/features/workspace/filters/components/active-filter-chips", () => ({
  ActiveFilterChips: ({ selectedTag }: { selectedTag: string }) => (
    <div>active-filter-chips:{selectedTag}</div>
  ),
}));

vi.mock("@/features/workspace/memos/components/memo-list", () => ({
  MemoListSection: ({ memos }: { memos: Array<{ id: string }> }) => (
    <div>memo-list:{memos.length}</div>
  ),
}));

vi.mock("@/features/workspace/memos/components/memo-note-editor-overlay", () => ({
  MemoNoteEditorOverlay: ({ open, variant }: { open: boolean; variant: string }) => (
    <div>memo-note-editor-overlay:{String(open)}:{variant}</div>
  ),
}));

describe("WorkspacePageFeature", () => {
  it("renders nothing when unauthenticated", () => {
    useWorkspacePageMock.mockReturnValue({
      auth: {
        hydrated: true,
        isAuthenticated: false,
      },
    });

    const { container } = render(<WorkspacePageFeature />);

    expect(container).toBeEmptyDOMElement();
  });

  it("renders the workspace layout and overlays when authenticated", () => {
    useWorkspacePageMock.mockReturnValue({
      auth: {
        hydrated: true,
        isAuthenticated: true,
        me: { nickname: "维摩" },
        userLoading: false,
      },
      filters: {
        selectedTag: "项目/重构",
        searchDraft: "",
        searchTerm: "",
        dateMode: "day",
        dateValue: "2026-03-31",
        dateLabel: "",
        activeHeatmapDate: "2026-03-31",
        hasDateFilter: true,
      },
      layout: {
        showDesktopSidebar: true,
        sidebarOpen: false,
        contentBottomStyle: undefined,
      },
      composer: {
        dialogOpen: true,
        draftMarkdown: "草稿",
        hasDraft: true,
        expanded: true,
        tags: ["项目/重构"],
        saving: false,
        editorRef: { current: null },
      },
      memos: {
        listQuery: {
          hasNextPage: false,
          isError: false,
          isLoading: false,
          isFetchingNextPage: false,
          isFetchNextPageError: false,
        },
        visible: [{ id: "1" }, { id: "2" }],
      },
      actions: {
        setDesktopSidebarCollapsed: vi.fn(),
        setSearchDraft: vi.fn(),
        handleDateModeChange: vi.fn(),
        setDateValue: vi.fn(),
        clearSearch: vi.fn(),
        clearDateFilter: vi.fn(),
        clearTagFilter: vi.fn(),
        handleOpenSidebar: vi.fn(),
        handleOpenComposer: vi.fn(),
        retryLoadMore: vi.fn(),
        loadMore: vi.fn(),
        setComposerDialogOpen: vi.fn(),
        setComposerDraftMarkdown: vi.fn(),
        setSidebarOpen: vi.fn(),
        handleHeatmapDateSelect: vi.fn(),
        handleComposerExpandedChange: vi.fn(),
        handleComposerSave: vi.fn(),
        handleComposerSaveFromEditor: vi.fn(),
        handleComposerAddTag: vi.fn(),
        handleComposerReplaceTag: vi.fn(),
        setSelectedTag: vi.fn(),
      },
    });

    render(<WorkspacePageFeature />);

    expect(screen.getByText("workspace-sidebar:维摩")).toBeInTheDocument();
    expect(screen.getByText("memo-filter-bar:false")).toBeInTheDocument();
    expect(screen.getByText("active-filter-chips:项目/重构")).toBeInTheDocument();
    expect(screen.getByText("memo-list:2")).toBeInTheDocument();
    expect(screen.getByText("memo-note-editor-overlay:true:create")).toBeInTheDocument();
    expect(screen.getByText("workspace-sidebar-sheet:false")).toBeInTheDocument();
  });
});
