"use client";

import Link from "next/link";
import { m } from "framer-motion";
import { ArrowRight, DoorOpen, PenSquare } from "lucide-react";

import { EntryAppPreview } from "@/components/entry/app-preview";
import { Button } from "@/components/ui/button";
import {
  pagePrimaryRevealPreset,
  pageSecondaryRevealPreset,
} from "@/lib/motion";
import { useAuthStore } from "@/store/auth-store";

export function HomePage() {
  const hydrated = useAuthStore((state) => state.hydrated);
  const accessToken = useAuthStore((state) => state.accessToken);
  const loggedIn = hydrated && Boolean(accessToken);

  return (
    <main className="page-shell-frame min-h-screen">
      <div className="page-shell flex min-h-screen flex-col overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur">
        <header className="flex items-center justify-between border-b border-border/70 px-5 py-4 sm:px-7">
          <Link href="/" className="text-base font-semibold tracking-[-0.03em] text-foreground">
            weimo
          </Link>
          <div className="flex items-center gap-2">
            {!loggedIn ? (
              <Button asChild variant="ghost" size="sm">
                <Link href="/register">注册</Link>
              </Button>
            ) : null}
            <Button asChild size="sm">
              <Link href={loggedIn ? "/me" : "/login"}>
                {loggedIn ? "进入应用" : "登录"}
              </Link>
            </Button>
          </div>
        </header>

        <section className="grid flex-1 lg:grid-cols-[0.84fr_1.16fr]">
          <m.div
            initial={pagePrimaryRevealPreset.initial}
            animate={pagePrimaryRevealPreset.animate}
            transition={pagePrimaryRevealPreset.transition}
            className="flex flex-col justify-between px-6 py-8 sm:px-8 sm:py-10 lg:px-10 lg:py-12"
          >
            <div className="max-w-xl">
              <p className="text-sm uppercase tracking-[0.34em] text-muted-foreground">
                Weimo React
              </p>
              <h1 className="mt-5 font-serif text-5xl leading-[0.94] tracking-[-0.05em] text-foreground sm:text-6xl">
                把念头放回
                <br />
                一条安静的流里。
              </h1>
              <p className="mt-6 max-w-md text-base leading-8 text-muted-foreground">
                写下，标记，回看。让快速记录和后续整理留在同一张桌面上。
              </p>

              <div className="mt-8 flex flex-wrap items-center gap-3">
                <Button asChild size="lg">
                  <Link href={loggedIn ? "/me" : "/login"}>
                    {loggedIn ? "继续记录" : "进入工作台"}
                    <ArrowRight />
                  </Link>
                </Button>
                {!loggedIn ? (
                  <Button asChild size="lg" variant="outline">
                    <Link href="/register">
                      <PenSquare />
                      创建账号
                    </Link>
                  </Button>
                ) : (
                  <Button asChild size="lg" variant="outline">
                    <Link href="/me">
                      <DoorOpen />
                      打开笔记流
                    </Link>
                  </Button>
                )}
              </div>
            </div>

            <div className="mt-10 grid gap-4 border-t border-border/70 pt-6 text-sm text-muted-foreground sm:grid-cols-3">
              <p>快速记录先于整理，输入应该比管理更靠前。</p>
              <p>标签是回看的入口，不是需要维护的负担。</p>
              <p>热力图与归档让记录节奏始终可见。</p>
            </div>
          </m.div>

          <m.div
            initial={pageSecondaryRevealPreset.initial}
            animate={pageSecondaryRevealPreset.animate}
            transition={pageSecondaryRevealPreset.transition}
            className="border-t border-border/70 p-4 sm:p-6 lg:border-t-0 lg:border-l"
          >
            <EntryAppPreview className="h-full" />
          </m.div>
        </section>
      </div>
    </main>
  );
}
