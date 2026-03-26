"use client";

import {
  startTransition,
  useDeferredValue,
  useEffect,
  useMemo,
  useState,
} from "react";
import { AnimatePresence, motion } from "framer-motion";
import { CalendarRange, Hash, Search, X } from "lucide-react";

import { AppHeader } from "@/components/workspace/app-header";
import { MemoComposer } from "@/components/workspace/memo-composer";
import { MemoList } from "@/components/workspace/memo-list";
import { Sidebar } from "@/components/workspace/sidebar";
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
import { useCurrentUserQuery, useMemoIdsQuery } from "@/hooks/use-weimo-data";
import { MEMO_PAGE_SIZE } from "@/lib/constants";
import type { MemoSearchQuery } from "@/lib/types";
import { cn } from "@/lib/utils";
import { useUiStore } from "@/store/ui-store";

export function WorkspaceScreen() {
  const { hydrated, isAuthenticated } = useAuthGuard("/me");
  const { data: me, isLoading: userLoading } = useCurrentUserQuery(
    hydrated && isAuthenticated,
  );
  const selectedTag = useUiStore((state) => state.selectedTag);
  const setSelectedTag = useUiStore((state) => state.setSelectedTag);
  const sidebarOpen = useUiStore((state) => state.sidebarOpen);
  const setSidebarOpen = useUiStore((state) => state.setSidebarOpen);
  const isMobile = useMediaQuery("(max-width: 1023px)");
  const [searchValue, setSearchValue] = useState("");
  const [dateMode, setDateMode] = useState<MemoDateFilterMode>("day");
  const [dateValue, setDateValue] = useState("");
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
  const { data: memoIds = [], isLoading: memoIdsLoading } = useMemoIdsQuery(
    memoSearch,
    hydrated && isAuthenticated,
  );

  const [page, setPage] = useState(1);
  const idsSignature = memoIds.join(",");

  useEffect(() => {
    startTransition(() => {
      setPage(1);
    });
  }, [selectedTag, dateFilter, searchTerm, idsSignature]);

  useEffect(() => {
    if (!isMobile) {
      setSidebarOpen(false);
    }
  }, [isMobile, setSidebarOpen]);

  if (!hydrated) {
    return (
      <main className="min-h-screen px-3 py-3 sm:px-4 sm:py-4">
        <div className="mx-auto grid min-h-[calc(100vh-1.5rem)] max-w-[1500px] gap-0 overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 lg:grid-cols-[318px_minmax(0,1fr)]">
          <Skeleton className="hidden h-full lg:block" />
          <div className="grid gap-0">
            <Skeleton className="h-24 border-b border-border/70" />
            <Skeleton className="h-52 border-b border-border/70" />
            <Skeleton className="min-h-[40vh]" />
          </div>
        </div>
      </main>
    );
  }

  if (!isAuthenticated) {
    return null;
  }

  const visibleIds = memoIds.slice(0, page * MEMO_PAGE_SIZE);
  const hasMore = visibleIds.length < memoIds.length;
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

  return (
    <main className="min-h-screen px-3 py-3 sm:px-4 sm:py-4">
      <div className="mx-auto flex min-h-[calc(100vh-1.5rem)] max-w-[1500px] overflow-hidden rounded-[2rem] border border-border/70 bg-panel/90 shadow-soft backdrop-blur">
        <aside className="hidden w-[318px] shrink-0 border-r border-border/70 lg:block">
          <Sidebar
            userName={me?.nickname}
            userLoading={userLoading}
            activeDate={activeHeatmapDate}
            onSelectDate={handleHeatmapDateSelect}
          />
        </aside>

        <section className="flex min-h-0 flex-1 flex-col">
          <AppHeader
            searchValue={searchValue}
            dateMode={dateMode}
            dateValue={dateValue}
            dateLabel={dateLabel}
            onSearchChange={setSearchValue}
            onClearSearch={() => setSearchValue("")}
            onDateModeChange={handleDateModeChange}
            onDateValueChange={setDateValue}
            onClearDateFilter={() => setDateValue("")}
            onOpenSidebar={() => setSidebarOpen(true)}
          />

          <MemoComposer />

          <div className="flex min-h-0 flex-1 flex-col px-4 pb-4 sm:px-6 sm:pb-6">
            <AnimatePresence initial={false}>
              {activeFilterCount > 0 ? (
                <motion.div
                  initial={{ opacity: 0, y: -8 }}
                  animate={{ opacity: 1, y: 0 }}
                  exit={{ opacity: 0, y: -6 }}
                  transition={{ duration: 0.18, ease: "easeOut" }}
                  className="flex flex-wrap items-center gap-2 border-b border-border/70 py-4"
                >
                  {selectedTag ? (
                    <button
                      type="button"
                      onClick={() => setSelectedTag("")}
                      className={cn(
                        "inline-flex items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground transition hover:bg-accent",
                      )}
                    >
                      <Hash className="h-3.5 w-3.5 text-muted-foreground" />
                      <span>{selectedTag}</span>
                      <X className="h-3.5 w-3.5 text-muted-foreground" />
                    </button>
                  ) : null}

                  {searchTerm ? (
                    <button
                      type="button"
                      onClick={() => setSearchValue("")}
                      className="inline-flex items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground transition hover:bg-accent"
                    >
                      <Search className="h-3.5 w-3.5 text-muted-foreground" />
                      <span>{searchTerm}</span>
                      <X className="h-3.5 w-3.5 text-muted-foreground" />
                    </button>
                  ) : null}

                  {dateLabel ? (
                    <button
                      type="button"
                      onClick={() => setDateValue("")}
                      className="inline-flex items-center gap-2 rounded-full bg-panel-soft px-3 py-1.5 text-sm text-foreground transition hover:bg-accent"
                    >
                      <CalendarRange className="h-3.5 w-3.5 text-muted-foreground" />
                      <span>{dateLabel}</span>
                      <X className="h-3.5 w-3.5 text-muted-foreground" />
                    </button>
                  ) : null}
                </motion.div>
              ) : null}
            </AnimatePresence>

            <MemoList
              ids={visibleIds}
              hasMore={hasMore}
              isEmpty={memoIds.length === 0}
              isLoading={memoIdsLoading}
              searchTerm={searchTerm}
              selectedTag={selectedTag}
              dateLabel={dateLabel}
              onClearSearch={() => setSearchValue("")}
              onClearDateFilter={() => setDateValue("")}
              onLoadMore={() => setPage((current) => current + 1)}
            />
          </div>
        </section>
      </div>

      <Sheet open={sidebarOpen} onOpenChange={setSidebarOpen}>
        <SheetContent
          side="left"
          hideCloseButton
          className="w-[88vw] max-w-[360px] p-0 lg:hidden"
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
