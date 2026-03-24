"use client";

import Link from "next/link";
import { motion } from "framer-motion";

import { Card } from "@/components/ui/card";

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
  return (
    <main className="relative min-h-screen overflow-hidden py-6">
      <div className="absolute inset-0 bg-dot-grid opacity-40" />
      <div className="container relative grid min-h-[calc(100vh-3rem)] gap-6 lg:grid-cols-[0.9fr_1.1fr]">
        <motion.section
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, ease: "easeOut" }}
          className="flex flex-col justify-between rounded-[2rem] border border-border/70 bg-[linear-gradient(180deg,rgba(196,111,61,0.1),transparent_28%),linear-gradient(160deg,rgba(255,255,255,0.48),rgba(255,255,255,0.18))] p-8 shadow-soft backdrop-blur"
        >
          <div>
            <Link href="/" className="text-sm uppercase tracking-[0.35em] text-muted-foreground">
              Weimo
            </Link>
            <h1 className="mt-5 max-w-md font-serif text-5xl leading-[0.95] tracking-[-0.04em]">
              回到那张安静的笔记工作台。
            </h1>
            <p className="mt-5 max-w-md text-sm leading-7 text-muted-foreground">
              新版界面把首页、认证和工作台拆开，让写作入口更轻、产品界面更稳，移动端也能自然使用。
            </p>
          </div>

          <div className="grid gap-3 text-sm text-muted-foreground sm:grid-cols-3">
            <div className="rounded-[1.35rem] border border-border/70 bg-panel/60 px-4 py-4">
              登录回跳
            </div>
            <div className="rounded-[1.35rem] border border-border/70 bg-panel/60 px-4 py-4">
              自动续期
            </div>
            <div className="rounded-[1.35rem] border border-border/70 bg-panel/60 px-4 py-4">
              深浅主题
            </div>
          </div>
        </motion.section>

        <motion.section
          initial={{ opacity: 0, x: 24 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.55, ease: "easeOut", delay: 0.05 }}
          className="flex items-center justify-center"
        >
          <Card className="w-full max-w-xl rounded-[2rem] border-border/70 bg-panel/92 p-8 shadow-pane backdrop-blur">
            <div className="mb-8 space-y-2">
              <p className="text-sm uppercase tracking-[0.32em] text-muted-foreground">
                Welcome Back
              </p>
              <h2 className="text-3xl font-semibold tracking-[-0.03em]">{title}</h2>
              <p className="text-sm leading-7 text-muted-foreground">{subtitle}</p>
            </div>
            {children}
          </Card>
        </motion.section>
      </div>
    </main>
  );
}
