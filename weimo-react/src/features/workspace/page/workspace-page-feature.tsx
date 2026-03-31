"use client";

import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/shared/ui/dialog";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/shared/ui/sheet";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";
import { Skeleton } from "@/shared/ui/skeleton";
import { ActiveFilterChips } from "@/features/workspace/filters/components/active-filter-chips";
import { MemoFilterBar } from "@/features/workspace/filters/components/memo-filter-bar";
import { WORKSPACE_HEADER_SKELETON_HEIGHT_CLASS } from "@/features/workspace/layout/workspace-header";
import { WorkspaceLayout } from "@/features/workspace/layout/workspace-layout";
import { MemoComposerSection } from "@/features/workspace/memos/components/memo-composer";
import { MemoListSection } from "@/features/workspace/memos/components/memo-list";
import { WorkspaceSidebar } from "@/features/workspace/sidebar/components/workspace-sidebar";
import { useWorkspacePage } from "@/features/workspace/page/use-workspace-page";
import { createSidebarSheetPreset } from "@/shared/motion/presets";

const workspaceSidebarSheetMotion = createSidebarSheetPreset("left");

function WorkspaceLoadingSkeleton() {
  return (
    <main className="page-shell-frame-tight box-border min-h-dvh">
      <div className="page-shell flex min-h-dvh rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur lg:items-start">
        <div className="hidden lg:sticky lg:top-0 lg:block lg:h-dvh lg:w-[318px] lg:shrink-0 lg:self-start">
          <div className="h-full overflow-hidden rounded-l-[1.95rem] border-r border-border/70">
            <Skeleton className="h-full w-full rounded-none" />
          </div>
        </div>
        <div className="flex min-h-dvh min-w-0 flex-1 flex-col overflow-hidden rounded-[1.95rem] lg:rounded-l-none">
          <Skeleton
            className={`${WORKSPACE_HEADER_SKELETON_HEIGHT_CLASS} rounded-none border-b border-border/70`}
          />
          <Skeleton className="h-52 rounded-none border-b border-border/70" />
          <div className="min-w-0 flex-1 px-4 pb-4 lg:px-6 lg:pb-6">
            <Skeleton className="h-full min-h-[320px] rounded-[1.5rem]" />
          </div>
        </div>
      </div>
    </main>
  );
}

export function WorkspacePageFeature() {
  const vm = useWorkspacePage();

  if (!vm.hydrated) {
    return <WorkspaceLoadingSkeleton />;
  }

  if (!vm.isAuthenticated) {
    return null;
  }

  return (
    <>
      <WorkspaceLayout
        showDesktopSidebar={vm.showDesktopSidebar}
        sidebar={
          <WorkspaceSidebar
            userName={vm.me?.nickname}
            userLoading={vm.userLoading}
            activeDate={vm.activeHeatmapDate}
            onSelectDate={vm.handleHeatmapDateSelect}
            onCollapse={() => vm.setDesktopSidebarCollapsed?.(true)}
          />
        }
        header={
          <MemoFilterBar
            searchValue={vm.searchDraft}
            dateMode={vm.dateMode}
            dateValue={vm.dateValue}
            dateLabel={vm.dateLabel}
            showSidebarToggle={!vm.showDesktopSidebar}
            isCompactWorkspace={vm.isCompactWorkspace}
            prefersTouchSurface={vm.prefersTouchSurface}
            hasComposerDraft={vm.hasComposerDraft}
            onSearchChange={vm.setSearchDraft}
            onClearSearch={vm.clearSearch}
            onDateModeChange={vm.handleDateModeChange}
            onDateValueChange={vm.setDateValue}
            onClearDateFilter={vm.clearDateFilter}
            onOpenSidebar={vm.handleOpenSidebar}
            onOpenComposer={vm.handleOpenComposer}
          />
        }
        composer={
          !vm.isCompactWorkspace ? (
            <MemoComposerSection
              tagTree={vm.tagTree}
              initialContent={vm.composerDraftMarkdown}
              expanded={vm.composerExpanded}
              onExpandedChange={vm.setComposerExpanded}
              onCancel={() => vm.setComposerExpanded(false)}
              onEmptyChange={vm.setComposerIsEmpty}
              onDraftChange={vm.setComposerDraftMarkdown}
            />
          ) : undefined
        }
        content={
          <div
            className="min-w-0 flex-1 px-4 pb-4 lg:px-6 lg:pb-6"
            style={vm.contentBottomStyle}
          >
            <div className="min-w-0">
              <ActiveFilterChips
                selectedTag={vm.selectedTag}
                searchTerm={vm.searchTerm}
                dateLabel={vm.dateLabel}
                onClearTag={vm.clearTagFilter}
                onClearSearch={vm.clearSearch}
                onClearDate={vm.clearDateFilter}
              />

              <MemoListSection
                memos={vm.visibleMemos}
                tagTree={vm.tagTree}
                hasMore={Boolean(vm.memoListQuery.hasNextPage)}
                isEmpty={vm.visibleMemos.length === 0}
                isInitialError={vm.memoListQuery.isError}
                isInitialLoading={vm.memoListQuery.isLoading}
                isLoadingMore={vm.memoListQuery.isFetchingNextPage}
                isLoadMoreError={vm.memoListQuery.isFetchNextPageError}
                searchTerm={vm.searchTerm}
                selectedTag={vm.selectedTag}
                dateLabel={vm.dateLabel}
                isCompactWorkspace={vm.isCompactWorkspace}
                prefersTouchSurface={vm.prefersTouchSurface}
                composerEntryMode={vm.isCompactWorkspace ? "header" : "inline"}
                onClearSearch={vm.clearSearch}
                onClearDateFilter={vm.clearDateFilter}
                onRetryLoadMore={vm.retryLoadMore}
                onLoadMore={vm.loadMore}
              />
            </div>
          </div>
        }
      />

      {vm.prefersTouchSurface ? (
        <ResponsiveBottomSheet
          open={vm.composerDialogOpen}
          onOpenChange={vm.setComposerDialogOpen}
          title="新建笔记"
          className="p-4"
        >
          <MemoComposerSection
            presentation="dialog"
            tagTree={vm.tagTree}
            initialContent={vm.composerDraftMarkdown}
            autoFocus
            onCancel={() => vm.setComposerDialogOpen(false)}
            onEmptyChange={vm.setComposerIsEmpty}
            onSaveSuccess={() => vm.setComposerDialogOpen(false)}
            onDraftChange={vm.setComposerDraftMarkdown}
          />
        </ResponsiveBottomSheet>
      ) : (
        <Dialog open={vm.composerDialogOpen} onOpenChange={vm.setComposerDialogOpen}>
          <DialogContent
            hideCloseButton
            className="max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96 p-4 lg:p-5 max-lg:top-[3%] max-lg:translate-y-0 max-lg:max-h-[52dvh] max-lg:min-h-0 max-lg:flex max-lg:flex-col"
          >
            <DialogTitle className="sr-only">新建笔记</DialogTitle>
            <DialogDescription className="sr-only">
              在弹窗中编写笔记并选择标签。
            </DialogDescription>

            <MemoComposerSection
              presentation="dialog"
              tagTree={vm.tagTree}
              initialContent={vm.composerDraftMarkdown}
              autoFocus
              onCancel={() => vm.setComposerDialogOpen(false)}
              onEmptyChange={vm.setComposerIsEmpty}
              onSaveSuccess={() => vm.setComposerDialogOpen(false)}
              onDraftChange={vm.setComposerDraftMarkdown}
            />
          </DialogContent>
        </Dialog>
      )}

      <Sheet open={vm.sidebarOpen} onOpenChange={vm.setSidebarOpen}>
        <SheetContent
          side="left"
          hideCloseButton
          motionPreset={workspaceSidebarSheetMotion}
          className="box-border flex flex-col overflow-hidden p-0 lg:hidden"
        >
          <SheetHeader className="sr-only">
            <SheetTitle>侧栏</SheetTitle>
            <SheetDescription>统计与标签筛选会在这里保持同步。</SheetDescription>
          </SheetHeader>
          <WorkspaceSidebar
            userName={vm.me?.nickname}
            userLoading={vm.userLoading}
            activeDate={vm.activeHeatmapDate}
            onSelectDate={vm.handleHeatmapDateSelect}
            onNavigate={() => vm.setSidebarOpen(false)}
            onClose={() => vm.setSidebarOpen(false)}
          />
        </SheetContent>
      </Sheet>
    </>
  );
}
