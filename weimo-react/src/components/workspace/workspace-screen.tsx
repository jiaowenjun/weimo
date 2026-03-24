"use client";

import { startTransition, useEffect, useState } from "react";

import { AppHeader } from "@/components/workspace/app-header";
import { MemoComposer } from "@/components/workspace/memo-composer";
import { MemoList } from "@/components/workspace/memo-list";
import { PageHeader } from "@/components/workspace/page-header";
import { Sidebar } from "@/components/workspace/sidebar";
import {
  Sheet,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
} from "@/components/ui/sheet";
import { Skeleton } from "@/components/ui/skeleton";
import { useAuthGuard } from "@/hooks/use-auth-guard";
import { useMediaQuery } from "@/hooks/use-media-query";
import { useCurrentUserQuery, useMemoIdsQuery } from "@/hooks/use-weimo-data";
import { MEMO_PAGE_SIZE } from "@/lib/constants";
import { useUiStore } from "@/store/ui-store";

export function WorkspaceScreen() {
  const { hydrated, isAuthenticated } = useAuthGuard("/me");
  const { data: me, isLoading: userLoading } = useCurrentUserQuery(
    hydrated && isAuthenticated,
  );
  const selectedTag = useUiStore((state) => state.selectedTag);
  const sidebarOpen = useUiStore((state) => state.sidebarOpen);
  const setSidebarOpen = useUiStore((state) => state.setSidebarOpen);
  const isMobile = useMediaQuery("(max-width: 1023px)");
  const { data: memoIds = [], isLoading: memoIdsLoading } = useMemoIdsQuery(
    selectedTag,
    hydrated && isAuthenticated,
  );

  const [page, setPage] = useState(1);
  const idsSignature = memoIds.join(",");

  useEffect(() => {
    startTransition(() => {
      setPage(1);
    });
  }, [selectedTag, idsSignature]);

  useEffect(() => {
    if (!isMobile) {
      setSidebarOpen(false);
    }
  }, [isMobile, setSidebarOpen]);

  if (!hydrated) {
    return (
      <main className="min-h-screen px-4 py-4 sm:px-6 sm:py-6">
        <div className="container grid gap-4">
          <Skeleton className="h-20 rounded-[2rem]" />
          <div className="grid gap-4 lg:grid-cols-[320px_minmax(0,1fr)]">
            <Skeleton className="h-[70vh] rounded-[2rem]" />
            <Skeleton className="h-[70vh] rounded-[2rem]" />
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
  const pageTitle = selectedTag ? selectedTag : "全部笔记";

  return (
    <main className="min-h-screen px-4 py-4 sm:px-6 sm:py-6">
      <div className="container flex min-h-[calc(100vh-2rem)] flex-col gap-4">
        <AppHeader
          userName={me?.nickname}
          userLoading={userLoading}
          onOpenSidebar={() => setSidebarOpen(true)}
        />

        <div className="grid min-h-0 flex-1 gap-4 lg:grid-cols-[320px_minmax(0,1fr)]">
          <aside className="hidden min-h-0 lg:block">
            <Sidebar />
          </aside>

          <section className="grid min-h-0 grid-rows-[auto_auto_minmax(0,1fr)] gap-4">
            <MemoComposer />
            <div className="rounded-[2rem] border border-border/70 bg-panel px-5 py-4 shadow-soft">
              <PageHeader
                title={pageTitle}
                totalCount={memoIds.length}
                visibleCount={visibleIds.length}
                hasMore={hasMore}
                loading={memoIdsLoading}
              />
            </div>
            <MemoList
              ids={visibleIds}
              hasMore={hasMore}
              isEmpty={memoIds.length === 0}
              isLoading={memoIdsLoading}
              onLoadMore={() => setPage((current) => current + 1)}
            />
          </section>
        </div>
      </div>

      <Sheet open={sidebarOpen} onOpenChange={setSidebarOpen}>
        <SheetContent side="left" className="px-4 py-6 lg:hidden">
          <SheetHeader className="mb-4">
            <SheetTitle>侧栏</SheetTitle>
            <SheetDescription>统计与标签筛选会在这里保持同步。</SheetDescription>
          </SheetHeader>
          <div className="h-[calc(100vh-6rem)]">
            <Sidebar />
          </div>
        </SheetContent>
      </Sheet>
    </main>
  );
}
