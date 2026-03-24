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
  onLoadMore: () => void;
}

export function MemoList({
  ids,
  hasMore,
  isEmpty,
  isLoading,
  onLoadMore,
}: MemoListProps) {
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
            <h3 className="mt-5 text-lg font-semibold">暂无笔记</h3>
            <p className="mt-2 max-w-sm text-sm leading-7 text-muted-foreground">
              先在上方快速记录里写下一段 Markdown，或从左侧标签树切换到其他上下文。
            </p>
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
