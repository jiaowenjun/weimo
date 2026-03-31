"use client";

import Link from "next/link";
import { useEffect, useRef } from "react";
import { m } from "framer-motion";

import { PageShell } from "@/shared/layout/page-shell";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { useKeyboardAvoidance } from "@/shared/hooks/use-keyboard-avoidance";
import {
  pagePrimaryRevealPreset,
  pageSecondaryRevealPreset,
} from "@/shared/motion/presets";

const KEYBOARD_BOTTOM_GAP_PX = 32;

function scrollFocusableIntoView() {
  const el = document.activeElement;
  if (
    el instanceof HTMLElement &&
    (el.tagName === "INPUT" ||
      el.tagName === "TEXTAREA" ||
      el.tagName === "SELECT" ||
      el.isContentEditable)
  ) {
    el.scrollIntoView({ block: "center", behavior: "smooth" });
  }
}

interface AuthPageShellProps {
  title: string;
  subtitle: string;
  children: React.ReactNode;
}

export function AuthPageShell({
  title,
  subtitle,
  children,
}: AuthPageShellProps) {
  const sectionRef = useRef<HTMLElement>(null);
  const { prefersTouchSurface } = useDeviceCapabilities();
  const { keyboardInsetBottom } = useKeyboardAvoidance(prefersTouchSurface);

  const keyboardOpen = keyboardInsetBottom > 0;
  const paddingBottomPx = keyboardOpen
    ? keyboardInsetBottom + KEYBOARD_BOTTOM_GAP_PX
    : undefined;

  useEffect(() => {
    if (!keyboardOpen) return;
    const id = requestAnimationFrame(() => {
      scrollFocusableIntoView();
    });
    return () => cancelAnimationFrame(id);
  }, [keyboardOpen, keyboardInsetBottom]);

  useEffect(() => {
    const node = sectionRef.current;
    if (!node) return;

    const onFocusIn = (e: FocusEvent) => {
      const target = e.target;
      if (
        target instanceof HTMLElement &&
        (target.tagName === "INPUT" ||
          target.tagName === "TEXTAREA" ||
          target.tagName === "SELECT" ||
          target.isContentEditable)
      ) {
        requestAnimationFrame(() => {
          target.scrollIntoView({ block: "center", behavior: "smooth" });
        });
      }
    };

    node.addEventListener("focusin", onFocusIn);
    return () => node.removeEventListener("focusin", onFocusIn);
  }, []);

  return (
    <PageShell innerClassName="overflow-y-auto overflow-x-hidden">
      <section
        ref={sectionRef}
        className="flex min-h-screen w-full items-center justify-center px-6 py-8 lg:px-10 lg:py-10"
        style={
          paddingBottomPx != null ? { paddingBottom: paddingBottomPx } : undefined
        }
      >
        <m.div
          initial={pagePrimaryRevealPreset.initial}
          animate={pagePrimaryRevealPreset.animate}
          transition={pagePrimaryRevealPreset.transition}
          className="w-full max-w-[28rem]"
        >
          <div className="space-y-2">
            <Link
              href="/"
              className="inline-flex text-lg font-semibold tracking-[-0.04em] text-foreground"
            >
              weimo
            </Link>
            <p className="text-sm leading-6 text-muted-foreground">
              记录、标记、回看。
            </p>
          </div>

          <m.div
            initial={pageSecondaryRevealPreset.initial}
            animate={pageSecondaryRevealPreset.animate}
            transition={pageSecondaryRevealPreset.transition}
            className="mt-8 border-t border-border/70 pt-8"
          >
            <div className="space-y-3">
              <h1 className="text-3xl font-semibold tracking-[-0.03em] text-foreground lg:text-[2rem]">
                {title}
              </h1>
              <p className="text-sm leading-7 text-muted-foreground">{subtitle}</p>
            </div>

            <div className="mt-8">{children}</div>
          </m.div>
        </m.div>
      </section>
    </PageShell>
  );
}
