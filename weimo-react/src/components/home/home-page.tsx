"use client";

import Link from "next/link";
import { motion } from "framer-motion";
import { ArrowRight, FolderTree, Flame, NotebookPen } from "lucide-react";

import { Button } from "@/components/ui/button";
import { useAuthStore } from "@/store/auth-store";

export function HomePage() {
  const hydrated = useAuthStore((state) => state.hydrated);
  const accessToken = useAuthStore((state) => state.accessToken);
  const loggedIn = hydrated && Boolean(accessToken);

  return (
    <main className="relative min-h-screen overflow-hidden">
      <div className="absolute inset-0 bg-dot-grid opacity-50" />
      <div className="absolute inset-x-0 top-0 h-48 bg-[radial-gradient(circle_at_top,rgba(202,104,46,0.24),transparent_65%)]" />

      <section className="relative flex min-h-screen items-center py-10">
        <div className="container grid items-center gap-12 lg:grid-cols-[1.15fr_0.85fr]">
          <motion.div
            initial={{ opacity: 0, y: 28 }}
            animate={{ opacity: 1, y: 0 }}
            transition={{ duration: 0.6, ease: "easeOut" }}
            className="max-w-3xl"
          >
            <p className="mb-4 text-sm uppercase tracking-[0.35em] text-muted-foreground">
              Weimo React
            </p>
            <h1 className="font-serif text-5xl leading-[0.95] tracking-[-0.04em] text-balance text-foreground sm:text-6xl lg:text-7xl">
              写作、标签与回顾，
              <br />
              在同一张工作台上完成。
            </h1>
            <p className="mt-6 max-w-xl text-base leading-8 text-muted-foreground sm:text-lg">
              `weimo-react` 用 React、Next.js、Tailwind CSS、shadcn/ui、Zustand
              与 TanStack Query 重建了旧版 Weimo，把轻量记录、层级标签和统计回看合成一个更顺手的写作面。
            </p>

            <div className="mt-8 flex flex-wrap items-center gap-3">
              <Button asChild size="lg">
                <Link href={loggedIn ? "/me" : "/login"}>
                  {loggedIn ? "进入应用" : "登录"}
                  <ArrowRight />
                </Link>
              </Button>
              {!loggedIn ? (
                <Button asChild size="lg" variant="outline">
                  <Link href="/register">创建账号</Link>
                </Button>
              ) : null}
            </div>

            <div className="mt-10 grid max-w-2xl gap-5 border-t border-border/70 pt-8 sm:grid-cols-3">
              <div className="space-y-2">
                <NotebookPen className="h-5 w-5 text-primary" />
                <h2 className="text-sm font-semibold">Markdown 工作流</h2>
                <p className="text-sm leading-6 text-muted-foreground">
                  写作、预览、快捷格式化和保存动作都留在同一处，不需要切页。
                </p>
              </div>
              <div className="space-y-2">
                <FolderTree className="h-5 w-5 text-primary" />
                <h2 className="text-sm font-semibold">标签树筛选</h2>
                <p className="text-sm leading-6 text-muted-foreground">
                  从层级标签进入上下文，再按列表继续精读和改写。
                </p>
              </div>
              <div className="space-y-2">
                <Flame className="h-5 w-5 text-primary" />
                <h2 className="text-sm font-semibold">回顾热力图</h2>
                <p className="text-sm leading-6 text-muted-foreground">
                  用最近 12 周的热力图和数字仪表盘，快速感知记录节奏。
                </p>
              </div>
            </div>
          </motion.div>

          <motion.div
            initial={{ opacity: 0, scale: 0.98 }}
            animate={{ opacity: 1, scale: 1 }}
            transition={{ duration: 0.7, delay: 0.1, ease: "easeOut" }}
            className="relative"
          >
            <div className="absolute -left-8 top-8 hidden h-28 w-28 rounded-full bg-primary/12 blur-3xl lg:block" />
            <div className="absolute -right-5 bottom-12 hidden h-32 w-32 rounded-full bg-sky-500/10 blur-3xl lg:block" />

            <div className="rounded-[2rem] border border-border/80 bg-panel/90 p-4 shadow-pane backdrop-blur">
              <div className="rounded-[1.6rem] border border-border/60 bg-panel-soft p-5">
                <div className="flex items-center justify-between border-b border-border/70 pb-4">
                  <div>
                    <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
                      Writing Surface
                    </p>
                    <p className="mt-1 font-serif text-3xl tracking-[-0.04em] text-foreground">
                      Weimo
                    </p>
                  </div>
                  <div className="rounded-full border border-border/70 px-3 py-1 text-xs text-muted-foreground">
                    Next.js App Router
                  </div>
                </div>

                <div className="mt-6 space-y-5">
                  <div className="rounded-[1.5rem] border border-border/60 bg-panel px-4 py-4">
                    <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
                      Quick Draft
                    </p>
                    <p className="mt-3 text-sm leading-7 text-foreground">
                      用 `#写作/随想` 收束在文末，保存后自动整理成标签树中的节点。
                    </p>
                  </div>

                  <div className="grid gap-4 sm:grid-cols-[0.88fr_1.12fr]">
                    <div className="rounded-[1.5rem] border border-border/60 bg-panel px-4 py-4">
                      <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
                        Stats
                      </p>
                      <div className="mt-4 grid grid-cols-3 gap-3 text-center">
                        <div>
                          <p className="text-2xl font-semibold">128</p>
                          <p className="text-xs text-muted-foreground">笔记</p>
                        </div>
                        <div>
                          <p className="text-2xl font-semibold">42</p>
                          <p className="text-xs text-muted-foreground">天</p>
                        </div>
                        <div>
                          <p className="text-2xl font-semibold">3.4</p>
                          <p className="text-xs text-muted-foreground">万字</p>
                        </div>
                      </div>
                    </div>

                    <div className="rounded-[1.5rem] border border-border/60 bg-panel px-4 py-4">
                      <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">
                        Heatmap
                      </p>
                      <div className="mt-4 grid grid-flow-col grid-rows-7 gap-1">
                        {Array.from({ length: 84 }).map((_, index) => (
                          <span
                            key={index}
                            className={`heat-cell heat-level-${index % 5}`}
                          />
                        ))}
                      </div>
                    </div>
                  </div>
                </div>
              </div>
            </div>
          </motion.div>
        </div>
      </section>
    </main>
  );
}
