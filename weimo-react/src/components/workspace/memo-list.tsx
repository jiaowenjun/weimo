"use client";

import { NotebookPen } from "lucide-react";

import { Button } from "@/components/ui/button";
import { ScrollArea } from "@/components/ui/scroll-area";
import { Skeleton } from "@/components/ui/skeleton";
import type { MemoId } from "@/lib/types";
import { MemoCard } from "@/components/workspace/memo-card";

interface MemoListProps {
  ids: MemoId[];
  hasMore: boolean;
  isEmpty: boolean;
  isLoading: boolean;
  searchTerm: string;
  selectedTag: string;
  dateLabel: string;
  onClearSearch: () => void;
  onClearDateFilter: () => void;
  onLoadMore: () => void;
}

export function MemoList({
  ids,
  hasMore,
  isEmpty,
  isLoading,
  searchTerm,
  selectedTag,
  dateLabel,
  onClearSearch,
  onClearDateFilter,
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
    : "先在上方快速记录里写下一段 Markdown，或从左侧标签树切换到其他上下文。";

  return (
    <ScrollArea className="h-full rounded-[2rem] border border-border/70 bg-panel px-4 py-4 shadow-soft">
      <div className="space-y-4 pr-2">
        {isLoading ? (
          <>
            <Skeleton className="h-24 w-full rounded-[1.75rem]" />
            <Skeleton className="h-24 w-full rounded-[1.75rem]" />
            <Skeleton className="h-24 w-full rounded-[1.75rem]" />
          </>
        ) : null}

        {!isLoading && isEmpty ? (
          <div className="flex min-h-[320px] flex-col items-center justify-center rounded-[1.75rem] border border-dashed border-border px-6 text-center">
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

        {!isLoading && !isEmpty ? ids.map((id) => <MemoCard key={id} id={id} />) : null}

        {!isLoading && !isEmpty ? (
          <div className="flex justify-center pt-2 pb-6">
            {hasMore ? (
              <Button variant="outline" onClick={onLoadMore}>
                加载更多
              </Button>
            ) : (
              <span className="text-sm text-muted-foreground">已加载全部笔记</span>
            )}
          </div>
        ) : null}
      </div>
    </ScrollArea>
  );
}
