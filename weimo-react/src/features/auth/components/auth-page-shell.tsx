"use client";

import { useEffect, useState } from "react";
import Link from "next/link";
import { useRouter } from "next/navigation";
import { m } from "framer-motion";

import { useDeviceCapabilities } from "@/shared/hooks/use-device-capabilities";
import { pagePrimaryRevealPreset, motionDuration } from "@/shared/motion/presets";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
} from "@/shared/ui/dialog";
import { ResponsiveBottomSheet } from "@/shared/ui/responsive-sheet-content";

interface AuthPageShellProps {
  title: string;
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
    </div>
  );
}

const CLOSE_DELAY_MS = Math.round(motionDuration.modal * 1000) + 40;

export function AuthPageShell({
  title,
  children,
}: AuthPageShellProps) {
  const { prefersTouchSurface } = useDeviceCapabilities();
  const router = useRouter();
  const [open, setOpen] = useState(false);

  useEffect(() => {
    setOpen(true);
  }, []);

  function handleOpenChange(nextOpen: boolean) {
    if (!nextOpen) {
      setOpen(false);
      setTimeout(() => router.push("/"), CLOSE_DELAY_MS);
    }
  }

  if (prefersTouchSurface) {
    return (
      <div className="fixed inset-0 bg-background">
        <m.div
          initial={pagePrimaryRevealPreset.initial}
          animate={pagePrimaryRevealPreset.animate}
          transition={pagePrimaryRevealPreset.transition}
          className="px-6 pb-4 pt-[max(env(safe-area-inset-top,0px),1rem)]"
        >
          <BrandHeader />
        </m.div>

        <ResponsiveBottomSheet
          open={open}
          onOpenChange={handleOpenChange}
          title={title}
        >
          <p className="text-lg font-semibold tracking-[-0.03em] text-foreground">
            {title}
          </p>
          <div className="mt-4">{children}</div>
        </ResponsiveBottomSheet>
      </div>
    );
  }

  return (
    <div className="min-h-screen bg-background">
      <Dialog open={open} onOpenChange={handleOpenChange}>
        <DialogContent className="w-[min(92vw,26rem)]">
          <DialogTitle className="text-xl font-semibold tracking-[-0.03em]">
            {title}
          </DialogTitle>
          <DialogDescription className="sr-only">
            {title === "登录" ? "使用已有账号登录" : "创建新账号"}
          </DialogDescription>
          {children}
        </DialogContent>
      </Dialog>
    </div>
  );
}
