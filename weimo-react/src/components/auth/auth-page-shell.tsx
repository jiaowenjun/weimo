"use client";

import Link from "next/link";
import { motion } from "framer-motion";

import { EntryAppPreview } from "@/components/entry/app-preview";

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
    <main className="min-h-screen px-4 py-4 sm:px-6">
      <div className="mx-auto grid min-h-[calc(100vh-2rem)] max-w-[1500px] overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur lg:grid-cols-[1.05fr_0.95fr]">
        <motion.section
          initial={{ opacity: 0, y: 20 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.5, ease: "easeOut" }}
          className="flex flex-col justify-between border-b border-border/70 px-6 py-8 sm:px-8 sm:py-10 lg:border-r lg:border-b-0 lg:px-10"
        >
          <div>
            <Link href="/" className="text-base font-semibold tracking-[-0.03em] text-foreground">
              weimo
            </Link>
            <p className="mt-4 text-sm uppercase tracking-[0.32em] text-muted-foreground">
              Note Flow
            </p>
            <h1 className="mt-4 max-w-md font-serif text-5xl leading-[0.95] tracking-[-0.05em] text-foreground">
              回到你的
              <br />
              笔记流里。
            </h1>
            <p className="mt-5 max-w-md text-base leading-8 text-muted-foreground">
              登录后继续记录，注册后立刻开始写下第一条想法。页面只保留最需要的动作。
            </p>
          </div>

          <div className="mt-8">
            <EntryAppPreview className="min-h-[360px]" />
          </div>
        </motion.section>

        <motion.section
          initial={{ opacity: 0, x: 24 }}
          animate={{ opacity: 1, x: 0 }}
          transition={{ duration: 0.55, ease: "easeOut", delay: 0.05 }}
          className="flex items-center justify-center px-6 py-8 sm:px-8 lg:px-10"
        >
          <div className="w-full max-w-md">
            <div className="mb-8 space-y-3">
              <p className="text-sm uppercase tracking-[0.32em] text-muted-foreground">
                Workspace Access
              </p>
              <h2 className="text-3xl font-semibold tracking-[-0.03em] text-foreground">
                {title}
              </h2>
              <p className="text-sm leading-7 text-muted-foreground">{subtitle}</p>
            </div>
            {children}
          </div>
        </motion.section>
      </div>
    </main>
  );
}
