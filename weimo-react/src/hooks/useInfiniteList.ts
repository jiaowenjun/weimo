"use client";

import { useMemo } from "react";
import type { InfiniteData } from "@tanstack/react-query";

export function useInfiniteList<TItem, TPage extends { items: TItem[] }>(
  data: InfiniteData<TPage> | undefined,
) {
  return useMemo(() => data?.pages.flatMap((page) => page.items) ?? [], [data]);
}
