"use client";

import Link from "next/link";
import { m } from "framer-motion";

import { PageShell } from "@/shared/layout/page-shell";
import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { useKeyboardAvoidance } from "@/shared/hooks/use-keyboard-avoidance";
import {
  pagePrimaryRevealPreset,
  pageSecondaryRevealPreset,
} from "@/shared/motion/presets";

interface AuthPageShellProps {
  title: string;
  subtitle: string;
  children: React.ReactNode;
}

function BrandHeader({ className }: { className?: string }) {
  return (
    <div className={className}>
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
  );
}

export function AuthPageShell({
  title,
  subtitle,
  children,
}: AuthPageShellProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();
  const { keyboardInsetBottom, isKeyboardOpen } = useKeyboardAvoidance(prefersTouchSurface);

  if (prefersTouchSurface) {
    return (
      <div
        className="fixed inset-x-0 top-0 flex flex-col bg-background transition-[bottom] duration-200 ease-out"
        style={{ bottom: `${keyboardInsetBottom}px` }}
      >
        <m.div
          initial={pagePrimaryRevealPreset.initial}
          animate={pagePrimaryRevealPreset.animate}
          transition={pagePrimaryRevealPreset.transition}
          className="shrink-0 px-6 pb-4 pt-[max(env(safe-area-inset-top,0px),1rem)]"
        >
          <BrandHeader />
        </m.div>

        <div className="mx-6 border-t border-border/70" />
        <div className="min-h-2 flex-1" />

        <m.div
          initial={pageSecondaryRevealPreset.initial}
          animate={pageSecondaryRevealPreset.animate}
          transition={pageSecondaryRevealPreset.transition}
          className="flex min-h-0 shrink flex-col overflow-hidden rounded-t-[1.75rem] border-x border-t border-border/70 bg-panel/88 shadow-soft backdrop-blur"
        >
          <div
            className="overflow-y-auto px-6 pt-6 transition-[padding-bottom] duration-200 ease-out"
            style={{
              paddingBottom: isKeyboardOpen
                ? "1.5rem"
                : "calc(env(safe-area-inset-bottom, 0px) + 1.5rem)",
            }}
          >
            <div className="space-y-2">
              <h1 className="text-2xl font-semibold tracking-[-0.03em] text-foreground">
                {title}
              </h1>
              <p className="text-sm leading-7 text-muted-foreground">
                {subtitle}
              </p>
            </div>
            <div className="mt-6">{children}</div>
          </div>
        </m.div>
      </div>
    );
  }

  return (
    <PageShell>
      <section className="flex min-h-screen w-full items-center justify-center px-6 py-8 lg:px-10 lg:py-10">
        <m.div
          initial={pagePrimaryRevealPreset.initial}
          animate={pagePrimaryRevealPreset.animate}
          transition={pagePrimaryRevealPreset.transition}
          className="w-full max-w-[28rem]"
        >
          <BrandHeader className="space-y-2" />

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
              <p className="text-sm leading-7 text-muted-foreground">
                {subtitle}
              </p>
            </div>

            <div className="mt-8">{children}</div>
          </m.div>
        </m.div>
      </section>
    </PageShell>
  );
}
