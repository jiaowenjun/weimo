"use client";

import { NotebookPen } from "lucide-react";
import InfiniteScroll from "react-infinite-scroll-component";

import { EmptyState } from "@/shared/feedback/empty-state";
import { ErrorState } from "@/shared/feedback/error-state";
import { LoadingBlock } from "@/shared/feedback/loading-block";
import { Button } from "@/shared/ui/button";
import { MemoCard } from "@/features/workspace/memos/components/memo-card";
import type { Memo, TagTree } from "@/features/workspace/model/workspace.types";

interface MemoListSectionProps {
  memos: Memo[];
  tagTree?: TagTree;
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
  prefersTouchSurface: boolean;
  composerEntryMode?: "inline" | "header";
  onClearSearch: () => void;
  onClearDateFilter: () => void;
  onRetryLoadMore: () => void;
  onLoadMore: () => void;
}

export function MemoListSection({
  memos,
  tagTree,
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
  prefersTouchSurface,
  composerEntryMode = "inline",
  onClearSearch,
  onClearDateFilter,
  onRetryLoadMore,
  onLoadMore,
}: MemoListSectionProps) {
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
      {isInitialLoading ? <LoadingBlock rows={3} /> : null}

      {!isInitialLoading && isInitialError ? (
        <ErrorState
          title="笔记列表暂时加载失败"
          description="搜索条件已经保留，稍后重试就可以继续从当前上下文恢复。"
        />
      ) : null}

      {!isInitialLoading && isEmpty ? (
        <EmptyState
          title={hasSearchContext ? "没有筛选结果" : "暂无笔记"}
          description={emptyDescription}
          icon={<NotebookPen className="h-10 w-10 text-muted-foreground" />}
          actions={
            <>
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
            </>
          }
        />
      ) : null}

      {!isInitialLoading && !isEmpty && !isInitialError ? (
        <InfiniteScroll
          dataLength={memos.length}
          next={onLoadMore}
          hasMore={hasMore}
          loader={<LoadingBlock rows={2} className="py-4" />}
          endMessage={
            <div className="flex justify-center py-4">
              <span className="text-sm text-muted-foreground">已加载全部笔记</span>
            </div>
          }
        >
          <div className="content-auto-list space-y-3">
            {memos.map((memo) => (
              <MemoCard
                key={memo.id}
                memo={memo}
                tagTree={tagTree}
                isCompactWorkspace={isCompactWorkspace}
                prefersTouchSurface={prefersTouchSurface}
              />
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
