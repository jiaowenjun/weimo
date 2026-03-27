"use client";

import { NotebookPen } from "lucide-react";
import InfiniteScroll from "react-infinite-scroll-component";

import { Button } from "@/components/ui/button";
import { Skeleton } from "@/components/ui/skeleton";
import type { Memo } from "@/lib/types";
import { MemoCard } from "@/components/workspace/memo-card";

interface MemoListProps {
  memos: Memo[];
  hasMore: boolean;
  isEmpty: boolean;
  isInitialError: boolean;
  isInitialLoading: boolean;
  isLoadingMore: boolean;
  isLoadMoreError: boolean;
  searchTerm: string;
  selectedTag: string;
  dateLabel: string;
  isCompactWorkspace: boolean;
  composerEntryMode?: "inline" | "header";
  scrollableTargetId: string;
  onClearSearch: () => void;
  onClearDateFilter: () => void;
  onRetryLoadMore: () => void;
  onLoadMore: () => void;
}

export function MemoList({
  memos,
  hasMore,
  isEmpty,
  isInitialError,
  isInitialLoading,
  isLoadingMore,
  isLoadMoreError,
  searchTerm,
  selectedTag,
  dateLabel,
  isCompactWorkspace,
  composerEntryMode = "inline",
  scrollableTargetId,
  onClearSearch,
  onClearDateFilter,
  onRetryLoadMore,
  onLoadMore,
}: MemoListProps) {
  const hasSearch = searchTerm.length > 0;
  const hasDateFilter = Boolean(dateLabel);
  const hasSearchContext = hasSearch || hasDateFilter;
  const contexts = [
    selectedTag ? `当前标签为 #${selectedTag}` : "",
    dateLabel,
  ].filter(Boolean);
  const contextSuffix = contexts.length > 0 ? `，${contexts.join("，")}` : "";
  const emptyDescription = hasSearchContext
    ? `没有找到${hasSearch ? `包含“${searchTerm}”的` : ""}笔记${contextSuffix}。试试换个条件。`
    : composerEntryMode === "header"
      ? "点右上角的新建按钮写下第一条笔记，或从左侧标签树切换到其他上下文。"
      : "先在上方快速记录里写下一段 Markdown，或从左侧标签树切换到其他上下文。";

  return (
    <div className="min-w-0 space-y-3 py-4">
      {isInitialLoading ? (
        <>
          <Skeleton className="h-28 w-full rounded-[1.5rem]" />
          <Skeleton className="h-28 w-full rounded-[1.5rem]" />
          <Skeleton className="h-28 w-full rounded-[1.5rem]" />
        </>
      ) : null}

      {!isInitialLoading && isInitialError ? (
        <div className="flex min-h-[240px] flex-col items-center justify-center rounded-[1.5rem] border border-destructive/20 bg-destructive/10 px-6 text-center">
          <h3 className="text-lg font-semibold text-destructive">笔记列表暂时加载失败</h3>
          <p className="mt-2 max-w-sm text-sm leading-7 text-destructive/80">
            搜索条件已经保留，稍后重试就可以继续从当前上下文恢复。
          </p>
        </div>
      ) : null}

      {!isInitialLoading && isEmpty ? (
        <div className="flex min-h-[320px] flex-col items-center justify-center rounded-[1.5rem] border border-dashed border-border/80 bg-background/56 px-6 text-center">
          <NotebookPen className="h-10 w-10 text-muted-foreground" />
          <h3 className="mt-5 text-lg font-semibold">
            {hasSearchContext ? "没有筛选结果" : "暂无笔记"}
          </h3>
          <p className="mt-2 max-w-sm text-sm leading-7 text-muted-foreground">
            {emptyDescription}
          </p>
          <div className="mt-5 flex flex-wrap justify-center gap-3">
            {hasSearch ? (
              <Button variant="outline" onClick={onClearSearch}>
                清空搜索
              </Button>
            ) : null}
            {hasDateFilter ? (
              <Button variant="outline" onClick={onClearDateFilter}>
                清空日期
              </Button>
            ) : null}
          </div>
        </div>
      ) : null}

      {!isInitialLoading && !isEmpty && !isInitialError ? (
        <InfiniteScroll
          dataLength={memos.length}
          next={onLoadMore}
          hasMore={hasMore}
          loader={
            <div className="space-y-3 py-4">
              <Skeleton className="h-28 w-full rounded-[1.5rem]" />
              <Skeleton className="h-28 w-full rounded-[1.5rem]" />
            </div>
          }
          endMessage={
            <div className="flex justify-center py-4">
              <span className="text-sm text-muted-foreground">已加载全部笔记</span>
            </div>
          }
          scrollableTarget={scrollableTargetId}
        >
          <div className="content-auto-list space-y-3">
            {memos.map((memo) => (
              <MemoCard key={memo.id} memo={memo} isCompactWorkspace={isCompactWorkspace} />
            ))}
          </div>
        </InfiniteScroll>
      ) : null}

      {!isInitialLoading && !isInitialError && !isEmpty && isLoadMoreError ? (
        <div className="flex justify-center py-2">
          <Button variant="outline" onClick={onRetryLoadMore}>
            重试加载更多
          </Button>
        </div>
      ) : null}

      {!isInitialLoading && !isInitialError && !isEmpty && isLoadingMore ? (
        <div className="sr-only" aria-live="polite">
          正在加载更多笔记
        </div>
      ) : null}
    </div>
  );
}
