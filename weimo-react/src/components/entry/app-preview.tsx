"use client";

import { cn } from "@/lib/utils";

const previewHeat = [
  0, 0, 1, 2, 0, 1, 2, 0, 1, 3, 1, 0, 2, 3, 2, 0, 1, 2, 4, 3, 1, 0, 1, 2,
  2, 0, 1, 3, 2, 1, 0, 1, 2, 4, 3, 1, 0, 1, 2, 2, 0, 1,
];

const previewMemos = [
  {
    time: "2026-03-25 23:41",
    content: "把想法先放进流里，再决定它要不要长成一篇完整的文章。",
    tag: "#写作",
  },
  {
    time: "2026-03-25 18:20",
    content: "标签不是分类学，而是回头寻找上下文时的一条短路。",
    tag: "#方法",
  },
  {
    time: "2026-03-24 09:12",
    content: "当界面安静下来，笔记才会重新回到内容本身。",
    tag: "#产品",
  },
];

export function EntryAppPreview({ className }: { className?: string }) {
  return (
    <div
      className={cn(
        "grid min-h-[440px] overflow-hidden rounded-[1.75rem] border border-border/70 bg-panel/96",
        "lg:grid-cols-[248px_minmax(0,1fr)]",
        className,
      )}
    >
      <aside className="border-b border-border/70 bg-panel-soft/72 px-4 py-5 lg:border-r lg:border-b-0">
        <div className="flex items-center gap-2">
          <p className="text-base font-semibold tracking-[-0.03em] text-foreground">weimo</p>
          <span className="rounded-full bg-primary/10 px-2 py-0.5 text-[10px] font-semibold uppercase tracking-[0.22em] text-primary">
            flow
          </span>
        </div>
        <p className="mt-1 text-xs text-muted-foreground">记录、标记、回看</p>

        <div className="mt-6 grid grid-cols-3 gap-3">
          {[
            ["55", "笔记"],
            ["8", "标签"],
            ["1229", "天"],
          ].map(([value, label]) => (
            <div key={label} className="space-y-1">
              <p className="text-[1.9rem] font-semibold tracking-[-0.05em] text-foreground">
                {value}
              </p>
              <p className="text-xs text-muted-foreground">{label}</p>
            </div>
          ))}
        </div>

        <div className="mt-4 grid grid-cols-7 gap-1.5">
          {previewHeat.map((level, index) => (
            <span key={index} className={`heat-cell heat-level-${level}`} />
          ))}
        </div>

        <div className="mt-6 space-y-1 border-t border-border/60 pt-4 text-sm">
          <div className="rounded-xl bg-primary px-3 py-2 font-medium text-primary-foreground">
            全部笔记
          </div>
          <div className="rounded-xl px-3 py-2 text-muted-foreground">今日回看</div>
          <div className="rounded-xl px-3 py-2 text-muted-foreground">归档检索</div>
        </div>

        <div className="mt-6 space-y-1 border-t border-border/60 pt-4 text-sm">
          <p className="px-3 text-[11px] uppercase tracking-[0.28em] text-muted-foreground">
            标签
          </p>
          {["思", "艺", "乐", "诗", "文"].map((tag) => (
            <div
              key={tag}
              className={cn(
                "rounded-xl px-3 py-2",
                tag === "艺"
                  ? "bg-background text-foreground"
                  : "text-muted-foreground",
              )}
            >
              #{tag}
            </div>
          ))}
        </div>
      </aside>

      <section className="flex min-h-0 flex-col bg-panel px-4 py-5">
        <div className="flex flex-wrap items-center gap-3 border-b border-border/70 pb-4">
          <div className="min-w-0">
            <p className="text-xs uppercase tracking-[0.26em] text-muted-foreground">Weimo</p>
            <p className="text-lg font-semibold tracking-[-0.03em] text-foreground">
              全部笔记
            </p>
          </div>
          <div className="ml-auto h-10 min-w-[220px] flex-1 rounded-full bg-panel-soft/95 px-4 py-2 text-sm text-muted-foreground">
            搜索正文
          </div>
        </div>

        <div className="border-b border-border/70 py-4">
          <div className="rounded-[1.4rem] border border-border/70 bg-panel-soft/68 px-4 py-4">
            <p className="text-sm text-muted-foreground">现在的想法是…</p>
            <div className="mt-6 flex items-center justify-between text-xs text-muted-foreground">
              <span># / Aa / @</span>
              <span className="rounded-full bg-background px-3 py-1 text-foreground">
                发送
              </span>
            </div>
          </div>
        </div>

        <div className="min-h-0 flex-1 space-y-3 overflow-hidden py-4">
          {previewMemos.map((memo) => (
            <article
              key={memo.time}
              className="rounded-[1.4rem] border border-border/60 bg-background/72 px-4 py-4"
            >
              <div className="flex items-center justify-between gap-3 text-xs text-muted-foreground">
                <span>{memo.time}</span>
                <span>...</span>
              </div>
              <p className="mt-3 text-[15px] leading-7 text-foreground">{memo.content}</p>
              <p className="mt-3 text-xs text-primary">{memo.tag}</p>
            </article>
          ))}
        </div>
      </section>
    </div>
  );
}
