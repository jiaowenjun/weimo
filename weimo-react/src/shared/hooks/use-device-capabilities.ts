"use client";

import { useMediaQuery } from "@/shared/hooks/use-media-query";

const WIDE_VIEWPORT_QUERY = "(min-width: 768px)";
const HOVER_QUERY = "(hover: hover)";
const COARSE_POINTER_QUERY = "(pointer: coarse)";

export function useDeviceCapabilities() {
  const isWide = useMediaQuery(WIDE_VIEWPORT_QUERY);
  const supportsHover = useMediaQuery(HOVER_QUERY);
  const hasCoarsePointer = useMediaQuery(COARSE_POINTER_QUERY);

  const prefersTouchSurface = hasCoarsePointer && !supportsHover;
  const prefersDesktopSurface = supportsHover && !hasCoarsePointer;

  return {
    isWide,
    supportsHover,
    hasCoarsePointer,
    prefersTouchSurface,
    prefersDesktopSurface,
  } as const;
}
