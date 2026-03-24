"use client";

import { Skeleton } from "@/components/ui/skeleton";

interface PageHeaderProps {
  title: string;
  totalCount: number;
  visibleCount: number;
  hasMore: boolean;
  loading: boolean;
}

export function PageHeader({
  title,
  totalCount,
  visibleCount,
  hasMore,
  loading,
}: PageHeaderProps) {
  const caption = loading
    ? ""
    : totalCount === 0
      ? "暂无笔记"
      : hasMore
        ? `已显示 ${visibleCount} / ${totalCount} 条`
        : `共 ${totalCount} 条`;

  return (
    <header className="space-y-1">
      <h1 className="text-2xl font-semibold tracking-[-0.03em] text-foreground">{title}</h1>
      {loading ? (
        <Skeleton className="h-4 w-28 rounded-full" />
      ) : (
        <p className="text-sm text-muted-foreground">{caption}</p>
      )}
    </header>
  );
}
