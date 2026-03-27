"use client";

import {
  startTransition,
  useDeferredValue,
  useEffect,
  useMemo,
  useRef,
  useState,
  type UIEvent,
} from "react";
import { AnimatePresence, m } from "framer-motion";
import { CalendarRange, Hash, Search, X } from "lucide-react";

import { AppHeader } from "@/components/workspace/app-header";
import { MemoComposer } from "@/components/workspace/memo-composer";
import { MemoList } from "@/components/workspace/memo-list";
import { Sidebar } from "@/components/workspace/sidebar";
import { ScrollArea } from "@/components/ui/scroll-area";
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

const MEMO_LIST_SCROLL_VIEWPORT_ID = "memo-list-scroll-viewport";
const MOBILE_SIDEBAR_MEDIA_QUERY = "(max-width: 1023px)";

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
  const [searchValue, setSearchValue] = useState("");
  const [dateMode, setDateMode] = useState<MemoDateFilterMode>("day");
  const [dateValue, setDateValue] = useState("");
  const [composerExpanded, setComposerExpanded] = useState(false);
  const [composerIsEmpty, setComposerIsEmpty] = useState(true);
  const memoListScrollTopRef = useRef(0);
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

  useEffect(() => {
    if (!isMobile) {
      setSidebarOpen(false);
    }
  }, [isMobile, setSidebarOpen]);

  if (!hydrated) {
    return (
      <main className="box-border h-dvh overflow-hidden px-3 sm:px-4">
        <div className="page-shell grid h-full gap-0 overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 lg:grid-cols-[318px_minmax(0,1fr)]">
          <Skeleton className="hidden h-full lg:block" />
          <div className="grid min-h-0 min-w-0 grid-rows-[auto_auto_minmax(0,1fr)] gap-0 overflow-hidden">
            <Skeleton className="h-24 border-b border-border/70" />
            <Skeleton className="h-52 border-b border-border/70" />
            <Skeleton className="h-full min-h-0" />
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

  function handleMemoListScroll(event: UIEvent<HTMLDivElement>) {
    const currentScrollTop = event.currentTarget.scrollTop;
    const previousScrollTop = memoListScrollTopRef.current;
    memoListScrollTopRef.current = currentScrollTop;

    if (currentScrollTop > previousScrollTop && composerExpanded && composerIsEmpty) {
      setComposerExpanded(false);
    }
  }

  function handleOpenSidebar() {
    if (window.matchMedia(MOBILE_SIDEBAR_MEDIA_QUERY).matches) {
      setSidebarOpen(true);
      return;
    }

    setDesktopSidebarCollapsed(false);
  }

  return (
    <main className="box-border h-dvh overflow-hidden px-3 sm:px-4">
      <div className="page-shell flex h-full overflow-hidden rounded-[2rem] border border-border/70 bg-panel/90 shadow-soft backdrop-blur">
        {!desktopSidebarCollapsed ? (
          <aside className="hidden h-full w-[318px] shrink-0 overflow-hidden border-r border-border/70 lg:block">
            <Sidebar
              userName={me?.nickname}
              userLoading={userLoading}
              activeDate={activeHeatmapDate}
              onSelectDate={handleHeatmapDateSelect}
              onCollapse={() => setDesktopSidebarCollapsed(true)}
            />
          </aside>
        ) : null}

        <section className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden">
          <AppHeader
            searchValue={searchValue}
            dateMode={dateMode}
            dateValue={dateValue}
            dateLabel={dateLabel}
            showSidebarToggle={desktopSidebarCollapsed}
            onSearchChange={setSearchValue}
            onClearSearch={() => setSearchValue("")}
            onDateModeChange={handleDateModeChange}
            onDateValueChange={setDateValue}
            onClearDateFilter={() => setDateValue("")}
            onOpenSidebar={handleOpenSidebar}
          />

          <MemoComposer
            expanded={composerExpanded}
            onExpandedChange={setComposerExpanded}
            onEmptyChange={setComposerIsEmpty}
          />

          <div className="flex min-h-0 min-w-0 flex-1 flex-col overflow-hidden px-4 pb-4 sm:px-6 sm:pb-6">
            <ScrollArea
              className="min-h-0 flex-1"
              viewportProps={{
                id: MEMO_LIST_SCROLL_VIEWPORT_ID,
                onScroll: handleMemoListScroll,
              }}
            >
              <div className="min-w-0 pr-3">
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
                  scrollableTargetId={MEMO_LIST_SCROLL_VIEWPORT_ID}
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
            </ScrollArea>
          </div>
        </section>
      </div>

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
