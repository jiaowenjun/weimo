"use client";

import { useEffect, useState } from "react";

interface KeyboardAvoidance {
  availableHeight: number | null;
  isKeyboardOpen: boolean;
}

/**
 * Monitors `window.visualViewport` to detect software keyboard presence and
 * compute the remaining visible height.  Falls back gracefully when the API is
 * unavailable (e.g. older browsers or SSR).
 *
 * @param active  Pass `false` to skip all listeners (e.g. on desktop).
 */
export function useKeyboardAvoidance(active: boolean): KeyboardAvoidance {
  const [availableHeight, setAvailableHeight] = useState<number | null>(null);

  useEffect(() => {
    if (!active) {
      setAvailableHeight(null);
      return;
    }

    const vv = window.visualViewport;
    if (!vv) {
      return;
    }

    const update = () => setAvailableHeight(vv.height);
    update();
    vv.addEventListener("resize", update);
    return () => vv.removeEventListener("resize", update);
  }, [active]);

  const isKeyboardOpen =
    availableHeight != null &&
    typeof window !== "undefined" &&
    availableHeight < window.innerHeight * 0.75;

  return { availableHeight, isKeyboardOpen };
}
