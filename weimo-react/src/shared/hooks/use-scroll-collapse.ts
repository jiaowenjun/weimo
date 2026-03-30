"use client";

import { useEffect, useRef } from "react";

interface UseScrollCollapseOptions {
  disabled?: boolean;
  expanded: boolean;
  canCollapse: boolean;
  onCollapse: () => void;
}

export function useScrollCollapse({
  disabled = false,
  expanded,
  canCollapse,
  onCollapse,
}: UseScrollCollapseOptions) {
  const previousScrollTopRef = useRef(0);

  useEffect(() => {
    if (typeof window === "undefined") {
      return;
    }

    previousScrollTopRef.current = window.scrollY;

    if (disabled) {
      return;
    }

    function handleWindowScroll() {
      const currentScrollTop = window.scrollY;
      const previousScrollTop = previousScrollTopRef.current;
      previousScrollTopRef.current = currentScrollTop;

      if (currentScrollTop > previousScrollTop && expanded && canCollapse) {
        onCollapse();
      }
    }

    window.addEventListener("scroll", handleWindowScroll, { passive: true });

    return () => {
      window.removeEventListener("scroll", handleWindowScroll);
    };
  }, [canCollapse, disabled, expanded, onCollapse]);
}
