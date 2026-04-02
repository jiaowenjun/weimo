"use client";

import type {
  Memo,
  MemoDateFilter,
  MemoFilters,
} from "@/features/workspace/model/workspace.types";

function matchesDateFilter(memo: Memo, filter?: MemoDateFilter) {
  if (!filter) {
    return true;
  }

  const createdAt = new Date(memo.createdAt);
  if (Number.isNaN(createdAt.getTime())) {
    return false;
  }

  const year = createdAt.getUTCFullYear();
  const month = createdAt.getUTCMonth() + 1;
  const day = createdAt.getUTCDate();

  if (filter.kind === "day") {
    return year === filter.year && month === filter.month && day === filter.day;
  }

  if (filter.kind === "month") {
    return year === filter.year && month === filter.month;
  }

  return year === filter.year;
}

function matchesTagFilter(memo: Memo, tag?: string) {
  const trimmed = tag?.trim();
  if (!trimmed) {
    return true;
  }

  const prefix = `${trimmed}/`;
  return memo.tags.some((memoTag) => memoTag === trimmed || memoTag.startsWith(prefix));
}

function matchesTextFilter(memo: Memo, contains?: string) {
  const trimmed = contains?.trim();
  if (!trimmed) {
    return true;
  }

  return memo.content.includes(trimmed);
}

export function memoMatchesFilters(memo: Memo, filters: MemoFilters) {
  return (
    matchesTagFilter(memo, filters.tag) &&
    matchesTextFilter(memo, filters.text?.contains) &&
    matchesDateFilter(memo, filters.created_at)
  );
}

export function remapMemoTagPath(tag: string, oldTag: string, newTag: string) {
  if (tag === oldTag) {
    return newTag;
  }

  const oldPrefix = `${oldTag}/`;
  if (tag.startsWith(oldPrefix)) {
    return `${newTag}${tag.slice(oldTag.length)}`;
  }

  return tag;
}
