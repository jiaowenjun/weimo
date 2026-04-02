"use client";

import { useMemo } from "react";

import { Skeleton } from "@/shared/ui/skeleton";
import { TagPickerList } from "@/features/workspace/tags/components/tag-picker-list";
import { useTagTreeQuery } from "@/features/workspace/tags/query/use-tag-tree-query";
import { flattenTagTree } from "@/features/workspace/tags/lib/tag-tree";

export interface TagPickerTreeProps {
  onPickTag: (tag: string) => void;
  /** Tags that cannot be selected (e.g. already on memo when adding). */
  excludeTags?: string[];
}

export function TagPickerTree({
  onPickTag,
  excludeTags = [],
}: TagPickerTreeProps) {
  const { data, isLoading } = useTagTreeQuery();
  const excludeSet = useMemo(() => new Set(excludeTags), [excludeTags]);

  const flatTags = useMemo(
    () => (data ? flattenTagTree(data.children).map((node) => node.tag) : []),
    [data],
  );

  return (
    <section className="min-w-0 pr-1">
      {isLoading ? (
        <div className="space-y-2">
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
          <Skeleton className="h-8 rounded-xl" />
        </div>
      ) : null}

      {!isLoading && data ? (
        <TagPickerList
          tags={flatTags}
          excludeSet={excludeSet}
          onPickTag={onPickTag}
        />
      ) : null}

      {!isLoading && !data ? (
        <p className="px-2 py-3 text-sm text-muted-foreground">暂无标签</p>
      ) : null}
    </section>
  );
}
