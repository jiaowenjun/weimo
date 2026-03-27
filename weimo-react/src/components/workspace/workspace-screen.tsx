"use client";

import {
  startTransition,
  useDeferredValue,
  useEffect,
  useMemo,
  useRef,
  useState,
} from "react";
import { AnimatePresence, m } from "framer-motion";
import { CalendarRange, Hash, Search, X } from "lucide-react";

import { AppHeader } from "@/components/workspace/app-header";
import { MemoComposer } from "@/components/workspace/memo-composer";
import { MemoList } from "@/components/workspace/memo-list";
import { Sidebar } from "@/components/workspace/sidebar";
import {
  Dialog,
  DialogContent,
  DialogHeader,
  DialogTitle,
} from "@/components/ui/dialog";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";
import { Skeleton } from "@/components/ui/skeleton";
import {
  adaptMemoDateInputValue,
  buildMemoDateFilter,
  formatMemoDateFilterLabel,
  getMemoDateFilterDay,
  type MemoDateFilterMode,
} from "@/lib/date-filter";
import { useAuthGuard } from "@/hooks/use-auth-guard";
import { useMediaQuery } from "@/hooks/use-media-query";
import {
  useCurrentUserQuery,
  useMemoSearchInfiniteQuery,
} from "@/hooks/use-weimo-data";
import { MEMO_PAGE_SIZE } from "@/lib/constants";
import { filterRevealPreset } from "@/lib/motion";
import type { MemoSearchQuery } from "@/lib/types";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui-store";

const COMPACT_WORKSPACE_MEDIA_QUERY = "(max-width: 768px)";
const MOBILE_SIDEBAR_MEDIA_QUERY = "(max-width: 1023px)";
const COMPACT_WORKSPACE_BOTTOM_PADDING = "calc(env(safe-area-inset-bottom, 0px) + 1.5rem)";

export function WorkspaceScreen() {
  const { hydrated, isAuthenticated } = useAuthGuard("/me");
  const { data: me, isLoading: userLoading } = useCurrentUserQuery(
    hydrated && isAuthenticated,
  );
  const selectedTag = useUiStore((state) => state.selectedTag);
  const setSelectedTag = useUiStore((state) => state.setSelectedTag);
  const desktopSidebarCollapsed = useUiStore(
    (state) => state.desktopSidebarCollapsed,
  );
  const setDesktopSidebarCollapsed = useUiStore(
    (state) => state.setDesktopSidebarCollapsed,
  );
  const sidebarOpen = useUiStore((state) => state.sidebarOpen);
  const setSidebarOpen = useUiStore((state) => state.setSidebarOpen);
  const isMobile = useMediaQuery(MOBILE_SIDEBAR_MEDIA_QUERY);
  const isCompactWorkspace = useMediaQuery(COMPACT_WORKSPACE_MEDIA_QUERY);
  const [searchValue, setSearchValue] = useState("");
  const [dateMode, setDateMode] = useState<MemoDateFilterMode>("day");
  const [dateValue, setDateValue] = useState("");
  const [composerExpanded, setComposerExpanded] = useState(false);
  const [composerIsEmpty, setComposerIsEmpty] = useState(true);
  const [composerDialogOpen, setComposerDialogOpen] = useState(false);
  const [composerDraftMarkdown, setComposerDraftMarkdown] = useState("");
  const pageScrollTopRef = useRef(0);
  const searchTerm = useDeferredValue(searchValue.trim());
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
  const {
    data: memoPages,
    isLoading: memosLoading,
    isError: memosError,
    hasNextPage,
    fetchNextPage,
    isFetchingNextPage,
    isFetchNextPageError,
  } = useMemoSearchInfiniteQuery(memoSearch, MEMO_PAGE_SIZE, hydrated && isAuthenticated);

  const visibleMemos = useMemo(
    () => memoPages?.pages.flatMap((page) => page.items) ?? [],
    [memoPages],
  );
  const showDesktopSidebar = !desktopSidebarCollapsed;

  useEffect(() => {
    if (!isMobile) {
      setSidebarOpen(false);
    }
  }, [isMobile, setSidebarOpen]);

  useEffect(() => {
    if (!isCompactWorkspace) {
      setComposerDialogOpen(false);
    }
  }, [isCompactWorkspace]);

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }

    pageScrollTopRef.current = window.scrollY;

    if (isCompactWorkspace) {
      return;
    }

    function handleWindowScroll() {
      const currentScrollTop = window.scrollY;
      const previousScrollTop = pageScrollTopRef.current;
      pageScrollTopRef.current = currentScrollTop;

      if (currentScrollTop > previousScrollTop && composerExpanded && composerIsEmpty) {
        setComposerExpanded(false);
      }
    }

    window.addEventListener("scroll", handleWindowScroll, { passive: true });

    return () => {
      window.removeEventListener("scroll", handleWindowScroll);
    };
  }, [composerExpanded, composerIsEmpty, isCompactWorkspace]);

  if (!hydrated) {
    return (
      <main className="page-shell-frame-tight box-border min-h-dvh">
        <div className="page-shell flex min-h-dvh rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur lg:items-start">
          <div className="hidden lg:sticky lg:top-0 lg:block lg:h-dvh lg:w-[318px] lg:shrink-0 lg:self-start">
            <div className="h-full overflow-hidden rounded-l-[1.95rem] border-r border-border/70">
              <Skeleton className="h-full w-full rounded-none" />
            </div>
          </div>
          <div className="flex min-h-dvh min-w-0 flex-1 flex-col overflow-hidden rounded-[1.95rem] lg:rounded-l-none">
            <Skeleton className="h-24 rounded-none border-b border-border/70" />
            <Skeleton className="h-52 rounded-none border-b border-border/70" />
            <div className="min-w-0 flex-1 px-4 pb-4 sm:px-6 sm:pb-6">
              <Skeleton className="h-full min-h-[320px] rounded-[1.5rem]" />
            </div>
          </div>
        </div>
      </main>
    );
  }

  if (!isAuthenticated) {
    return null;
  }

  const activeFilterCount =
    Number(Boolean(selectedTag)) + Number(Boolean(searchTerm)) + Number(Boolean(dateLabel));
  const hasComposerDraft = composerDraftMarkdown.trim().length > 0;
  const contentBottomStyle = isCompactWorkspace
    ? {
        paddingBottom: COMPACT_WORKSPACE_BOTTOM_PADDING,
      }
    : undefined;

  function handleDateModeChange(nextMode: MemoDateFilterMode) {
    setDateMode(nextMode);
    setDateValue((current) => adaptMemoDateInputValue(current, nextMode));
  }

  function handleHeatmapDateSelect(date: string) {
    setDateMode("day");
    setDateValue(date);

    if (isMobile) {
      setSidebarOpen(false);
    }
  }

  function handleOpenSidebar() {
    if (window.matchMedia(MOBILE_SIDEBAR_MEDIA_QUERY).matches) {
      setSidebarOpen(true);
      return;
    }

    setDesktopSidebarCollapsed(false);
  }

  function handleOpenComposer() {
    if (window.matchMedia(COMPACT_WORKSPACE_MEDIA_QUERY).matches) {
      setComposerDialogOpen(true);
      return;
    }

    setComposerExpanded(true);
  }

  const memoListContent = (
    <div className="min-w-0">
      <AnimatePresence initial={false}>
        {activeFilterCount > 0 ? (
          <m.div
            initial={filterRevealPreset.initial}
            animate={filterRevealPreset.animate}
            exit={filterRevealPreset.exit}
            transition={filterRevealPreset.transition}
            className="flex min-w-0 flex-wrap items-center gap-2 border-b border-border/70 py-4"
          >
            {selectedTag ? (
              <button
                type="button"
                onClick={() => setSelectedTag("")}
                className={cn(
                  "transition-interactive inline-flex min-w-0 max-w-full items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground hover:bg-accent",
                )}
              >
                <Hash className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
                <span className="truncate">{selectedTag}</span>
                <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              </button>
            ) : null}

            {searchTerm ? (
              <button
                type="button"
                onClick={() => setSearchValue("")}
                className="transition-interactive inline-flex min-w-0 max-w-full items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground hover:bg-accent"
              >
                <Search className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
                <span className="truncate">{searchTerm}</span>
                <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              </button>
            ) : null}

            {dateLabel ? (
              <button
                type="button"
                onClick={() => setDateValue("")}
                className="transition-interactive inline-flex min-w-0 max-w-full items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground hover:bg-accent"
              >
                <CalendarRange className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
                <span className="truncate">{dateLabel}</span>
                <X className="h-3.5 w-3.5 shrink-0 text-muted-foreground" />
              </button>
            ) : null}
          </m.div>
        ) : null}
      </AnimatePresence>

      <MemoList
        memos={visibleMemos}
        hasMore={Boolean(hasNextPage)}
        isEmpty={visibleMemos.length === 0}
        isInitialError={memosError}
        isInitialLoading={memosLoading}
        isLoadingMore={isFetchingNextPage}
        isLoadMoreError={isFetchNextPageError}
        searchTerm={searchTerm}
        selectedTag={selectedTag}
        dateLabel={dateLabel}
        isCompactWorkspace={isCompactWorkspace}
        composerEntryMode={isCompactWorkspace ? "header" : "inline"}
        onClearSearch={() => setSearchValue("")}
        onClearDateFilter={() => setDateValue("")}
        onRetryLoadMore={() => {
          startTransition(() => {
            void fetchNextPage();
          });
        }}
        onLoadMore={() => {
          if (hasNextPage && !isFetchingNextPage && !isFetchNextPageError) {
            startTransition(() => {
              void fetchNextPage();
            });
          }
        }}
      />
    </div>
  );

  return (
    <main className="page-shell-frame-tight box-border min-h-dvh">
      <div className="page-shell flex min-h-dvh rounded-[2rem] border border-border/70 bg-panel/90 shadow-soft backdrop-blur lg:items-start">
        {showDesktopSidebar ? (
          <aside className="hidden lg:sticky lg:top-0 lg:block lg:h-dvh lg:w-[318px] lg:shrink-0 lg:self-start">
            <div className="h-full overflow-hidden rounded-l-[1.95rem] border-r border-border/70">
              <Sidebar
                userName={me?.nickname}
                userLoading={userLoading}
                activeDate={activeHeatmapDate}
                onSelectDate={handleHeatmapDateSelect}
                onCollapse={() => setDesktopSidebarCollapsed(true)}
              />
            </div>
          </aside>
        ) : null}

        <section
          className={cn(
            "flex min-h-dvh min-w-0 flex-1 flex-col overflow-hidden rounded-[1.95rem]",
            showDesktopSidebar && "lg:rounded-l-none",
          )}
        >
          <AppHeader
            searchValue={searchValue}
            dateMode={dateMode}
            dateValue={dateValue}
            dateLabel={dateLabel}
            showSidebarToggle={desktopSidebarCollapsed}
            isCompactWorkspace={isCompactWorkspace}
            hasComposerDraft={hasComposerDraft}
            onSearchChange={setSearchValue}
            onClearSearch={() => setSearchValue("")}
            onDateModeChange={handleDateModeChange}
            onDateValueChange={setDateValue}
            onClearDateFilter={() => setDateValue("")}
            onOpenSidebar={handleOpenSidebar}
            onOpenComposer={handleOpenComposer}
          />

          {!isCompactWorkspace ? (
            <MemoComposer
              initialContent={composerDraftMarkdown}
              expanded={composerExpanded}
              onExpandedChange={setComposerExpanded}
              onEmptyChange={setComposerIsEmpty}
              onDraftChange={setComposerDraftMarkdown}
            />
          ) : null}

          <div
            className="min-w-0 flex-1 px-4 pb-4 sm:px-6 sm:pb-6"
            style={contentBottomStyle}
          >
            {memoListContent}
          </div>
        </section>
      </div>

      <Dialog open={composerDialogOpen} onOpenChange={setComposerDialogOpen}>
        <DialogContent className="max-h-[calc(100dvh-1rem)] w-[min(calc(100vw-1rem),44rem)] overflow-hidden rounded-[1.75rem] border-border/70 bg-panel/96 p-4 sm:p-5">
          <DialogHeader className="pr-8">
            <DialogTitle className="text-base tracking-[-0.02em] text-foreground">
              新建笔记
            </DialogTitle>
          </DialogHeader>

          <MemoComposer
            presentation="dialog"
            initialContent={composerDraftMarkdown}
            autoFocus
            onCancel={() => setComposerDialogOpen(false)}
            onEmptyChange={setComposerIsEmpty}
            onSaveSuccess={() => setComposerDialogOpen(false)}
            onDraftChange={setComposerDraftMarkdown}
          />
        </DialogContent>
      </Dialog>

      <Sheet open={sidebarOpen} onOpenChange={setSidebarOpen}>
        <SheetContent
          side="left"
          hideCloseButton
          className="box-border flex flex-col overflow-hidden p-0 lg:hidden"
        >
          <SheetHeader className="sr-only">
            <SheetTitle>侧栏</SheetTitle>
            <SheetDescription>统计与标签筛选会在这里保持同步。</SheetDescription>
          </SheetHeader>
          <Sidebar
            userName={me?.nickname}
            userLoading={userLoading}
            activeDate={activeHeatmapDate}
            onSelectDate={handleHeatmapDateSelect}
            onNavigate={() => setSidebarOpen(false)}
            onClose={() => setSidebarOpen(false)}
          />
        </SheetContent>
      </Sheet>
    </main>
  );
}
