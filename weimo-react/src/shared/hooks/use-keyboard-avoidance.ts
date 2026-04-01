"use client";

import { useEffect, useState } from "react";

interface KeyboardAvoidance {
  availableHeight: number | null;
  isKeyboardOpen: boolean;
  /** Distance from bottom of layout viewport to bottom of visual viewport (keyboard / browser chrome). */
  keyboardInsetBottom: number;
}

interface VisualViewportMetrics {
  height: number;
  offsetTop: number;
}

/**
 * Monitors `window.visualViewport` to detect software keyboard presence and
 * compute the remaining visible height.  Falls back gracefully when the API is
 * unavailable (e.g. older browsers or SSR).
 *
 * @param active  Pass `false` to skip all listeners (e.g. on desktop).
 */
export function useKeyboardAvoidance(active: boolean): KeyboardAvoidance {
  const [metrics, setMetrics] = useState<VisualViewportMetrics | null>(null);

  useEffect(() => {
    if (!active) {
      setMetrics(null);
      return;
    }

    const vv = window.visualViewport;
    if (!vv) {
      return;
    }

    let rafId = 0;
    const update = () => {
      cancelAnimationFrame(rafId);
      rafId = requestAnimationFrame(() => {
        setMetrics({ height: vv.height, offsetTop: vv.offsetTop });
      });
    };
    update();
    vv.addEventListener("resize", update);
    vv.addEventListener("scroll", update);
    return () => {
      cancelAnimationFrame(rafId);
      vv.removeEventListener("resize", update);
      vv.removeEventListener("scroll", update);
    };
  }, [active]);

  const activeMetrics = active ? metrics : null;
  const availableHeight = activeMetrics?.height ?? null;

  const isKeyboardOpen =
    availableHeight != null &&
    availableHeight < window.innerHeight * 0.75;

  const keyboardInsetBottom =
    activeMetrics != null && isKeyboardOpen
      ? Math.max(0, window.innerHeight - activeMetrics.offsetTop - activeMetrics.height)
      : 0;

  return { availableHeight, isKeyboardOpen, keyboardInsetBottom };
}
