"use client";

import { Skeleton } from "@/shared/ui/skeleton";
import { ActiveFilterChips } from "@/features/workspace/filters/components/active-filter-chips";
import { MemoFilterBar } from "@/features/workspace/filters/components/memo-filter-bar";
import { WORKSPACE_HEADER_SKELETON_HEIGHT_CLASS } from "@/features/workspace/layout/workspace-header";
import { WORKSPACE_PAGE_CONTENT_PADDING_CLASS } from "@/features/workspace/layout/workspace-layout-classes";
import { WorkspaceLayout } from "@/features/workspace/layout/workspace-layout";
import { MemoListSection } from "@/features/workspace/memos/components/memo-list";
import { MemoNoteEditorOverlay } from "@/features/workspace/memos/components/memo-note-editor-overlay";
import { WorkspaceSidebar } from "@/features/workspace/sidebar/components/workspace-sidebar";
import { WorkspaceSidebarSheet } from "@/features/workspace/sidebar/components/workspace-sidebar-sheet";
import { useWorkspacePage } from "@/features/workspace/page/use-workspace-page";

function WorkspaceLoadingSkeleton() {
  return (
    <main className="page-shell-frame-tight box-border min-h-dvh">
      <div className="page-shell flex min-h-dvh rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur lg:items-start">
        <div className="hidden lg:sticky lg:top-0 lg:block lg:h-dvh lg:w-[var(--workspace-sidebar-width)] lg:shrink-0 lg:self-start">
          <div className="h-full overflow-hidden rounded-l-[1.95rem] border-r border-border/70">
            <Skeleton className="h-full w-full rounded-none" />
          </div>
        </div>
        <div className="flex min-h-dvh min-w-0 flex-1 flex-col overflow-hidden rounded-[1.95rem] lg:rounded-l-none">
          <Skeleton
            className={`${WORKSPACE_HEADER_SKELETON_HEIGHT_CLASS} rounded-none border-b border-border/70`}
          />
          <div className={WORKSPACE_PAGE_CONTENT_PADDING_CLASS}>
            <Skeleton className="h-full min-h-[320px] rounded-[1.5rem]" />
          </div>
        </div>
      </div>
    </main>
  );
}

export function WorkspacePageFeature() {
  const vm = useWorkspacePage();

  if (!vm.auth.hydrated) {
    return <WorkspaceLoadingSkeleton />;
  }

  if (!vm.auth.isAuthenticated) {
    return null;
  }

  return (
    <>
      <WorkspaceLayout
        showDesktopSidebar={vm.layout.showDesktopSidebar}
        sidebar={
          <WorkspaceSidebar
            userName={vm.auth.me?.nickname}
            userLoading={vm.auth.userLoading}
            activeDate={vm.filters.activeHeatmapDate}
            hasDateFilter={vm.filters.hasDateFilter}
            onSelectDate={vm.actions.handleHeatmapDateSelect}
            onCollapse={() => vm.actions.setDesktopSidebarCollapsed?.(true)}
          />
        }
        header={
          <MemoFilterBar
            searchValue={vm.filters.searchDraft}
            dateLabel={vm.filters.dateLabel}
            dateMode={vm.filters.dateMode}
            dateValue={vm.filters.dateValue}
            showSidebarToggle={!vm.layout.showDesktopSidebar}
            hasComposerDraft={vm.composer.hasDraft}
            onSearchChange={vm.actions.setSearchDraft}
            onClearSearch={vm.actions.clearSearch}
            onDateModeChange={vm.actions.handleDateModeChange}
            onDateValueChange={vm.actions.setDateValue}
            onClearDateFilter={vm.actions.clearDateFilter}
            onOpenSidebar={vm.actions.handleOpenSidebar}
            onOpenComposer={vm.actions.handleOpenComposer}
          />
        }
        content={
          <div
            className={WORKSPACE_PAGE_CONTENT_PADDING_CLASS}
            style={vm.layout.contentBottomStyle}
          >
            <div className="min-w-0">
              <ActiveFilterChips
                selectedTag={vm.filters.selectedTag}
                searchTerm={vm.filters.searchTerm}
                dateLabel={vm.filters.dateLabel}
                onClearTag={vm.actions.clearTagFilter}
                onClearSearch={vm.actions.clearSearch}
                onClearDate={vm.actions.clearDateFilter}
              />

              <MemoListSection
                memos={vm.memos.visible}
                hasMore={Boolean(vm.memos.listQuery.hasNextPage)}
                isEmpty={vm.memos.visible.length === 0}
                isInitialError={vm.memos.listQuery.isError}
                isInitialLoading={vm.memos.listQuery.isLoading}
                isLoadingMore={vm.memos.listQuery.isFetchingNextPage}
                isLoadMoreError={vm.memos.listQuery.isFetchNextPageError}
                searchTerm={vm.filters.searchTerm}
                selectedTag={vm.filters.selectedTag}
                dateLabel={vm.filters.dateLabel}
                composerEntryMode="header"
                onClearSearch={vm.actions.clearSearch}
                onClearDateFilter={vm.actions.clearDateFilter}
                onRetryLoadMore={vm.actions.retryLoadMore}
                onLoadMore={vm.actions.loadMore}
              />
            </div>
          </div>
        }
      />

      <MemoNoteEditorOverlay
        variant="create"
        open={vm.composer.dialogOpen}
        onOpenChange={vm.actions.setComposerDialogOpen}
        initialContent={vm.composer.draftMarkdown}
        tags={vm.composer.tags}
        saving={vm.composer.saving}
        editorRef={vm.composer.editorRef}
        autoFocus
        expanded={vm.composer.expanded}
        onDraftChange={vm.actions.setComposerDraftMarkdown}
        onExpandedChange={vm.actions.handleComposerExpandedChange}
        onSave={vm.actions.handleComposerSave}
        onCancel={() => vm.actions.setComposerDialogOpen(false)}
        onSaveFromEditor={vm.actions.handleComposerSaveFromEditor}
        onTagClick={vm.actions.setSelectedTag}
        onAddTag={vm.actions.handleComposerAddTag}
        onReplaceTag={vm.actions.handleComposerReplaceTag}
      />

      <WorkspaceSidebarSheet
        open={vm.layout.sidebarOpen}
        onOpenChange={vm.actions.setSidebarOpen}
        userName={vm.auth.me?.nickname}
        userLoading={vm.auth.userLoading}
        activeDate={vm.filters.activeHeatmapDate}
        hasDateFilter={vm.filters.hasDateFilter}
        onSelectDate={vm.actions.handleHeatmapDateSelect}
      />
    </>
  );
}
