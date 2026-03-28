"use client";

import { ChevronRight, Hash, Search } from "lucide-react";

const mockHeat = [
  0, 1, 1, 2, 0, 1, 2, 0, 1, 2, 3, 0, 1, 2, 2, 0, 1, 2, 3, 1, 0, 1, 2, 1, 0,
  1, 2, 3,
];

const mockTagTree = [
  { label: "写作" },
  { label: "方法", children: ["方法/结构"] },
];

const mockMemos = [
  {
    time: "09:20",
    content: "当输入足够轻，写作会变成一种自然反应。",
    tag: "#写作",
  },
  {
    time: "13:45",
    content: "标签不是分类学，而是帮回看建立方法。",
    tag: "#方法",
  },
  {
    time: "22:08",
    content: "方法一旦长出层级，回看就更容易回到结构。",
    tag: "#方法/结构",
  },
];

export function HomeHeroMock() {
  return (
    <div className="home-hero-mock">
      <div className="home-hero-mock-sidebar">
        <div className="home-hero-sidebar-header">
          <p className="text-base leading-none font-semibold tracking-[-0.03em] text-foreground">
            张三
          </p>
        </div>

        <div className="mt-5 grid grid-cols-2 gap-x-5 gap-y-3">
          <div>
            <p className="text-[1.6rem] font-semibold tracking-[-0.05em] text-foreground">55</p>
            <p className="text-[11px] text-muted-foreground">笔记</p>
          </div>
          <div>
            <p className="text-[1.6rem] font-semibold tracking-[-0.05em] text-foreground">8</p>
            <p className="text-[11px] text-muted-foreground">标签</p>
          </div>
        </div>

        <div className="mt-5 grid grid-cols-7 gap-1">
          {mockHeat.map((level, index) => (
            <span key={index} className={`home-hero-heat home-hero-heat-${level}`} />
          ))}
        </div>

        <div className="home-hero-sidebar-nav">
          <p className="rounded-lg bg-primary/12 px-3 py-2 font-medium text-primary">全部笔记</p>
          <p className="mt-1 px-3 py-2 text-muted-foreground">今日回看</p>
        </div>

        <div className="home-hero-sidebar-tree">
          <div className="home-hero-tag-tree">
            {mockTagTree.map((node) => (
              <div key={node.label}>
                <div className="home-hero-tag-node">
                  <span
                    className={`home-hero-tag-icon ${node.children ? "home-hero-tag-icon-expanded" : ""}`}
                  >
                    {node.children ? (
                      <ChevronRight className="h-3.5 w-3.5" />
                    ) : (
                      <Hash className="h-3.5 w-3.5" />
                    )}
                  </span>
                  <span>{node.label}</span>
                </div>

                {node.children ? (
                  <div className="home-hero-tag-children">
                    {node.children.map((child) => (
                      <div key={child} className="home-hero-tag-node">
                        <span className="home-hero-tag-icon">
                          <Hash className="h-3.5 w-3.5" />
                        </span>
                        <span>{child}</span>
                      </div>
                    ))}
                  </div>
                ) : null}
              </div>
            ))}
          </div>
        </div>
      </div>

      <div className="home-hero-mock-main">
        <div className="home-hero-mock-toolbar">
          <p className="text-lg font-semibold tracking-[-0.03em] text-foreground">weimo</p>

          <div className="home-hero-search" aria-hidden="true">
            <Search className="h-4 w-4 shrink-0 text-muted-foreground" />
            <span className="home-hero-search-label">搜索</span>
          </div>
        </div>

        <div className="mt-4 rounded-2xl border border-border/70 bg-panel-soft/76 px-4 py-4">
          <p className="text-sm text-muted-foreground">现在的想法是...</p>
          <div className="mt-5 flex items-center justify-between text-xs text-muted-foreground">
            <span># / @ / Aa</span>
            <span className="rounded-full bg-background px-3 py-1 text-foreground">发送</span>
          </div>
        </div>

        <div className="mt-4 space-y-2.5">
          {mockMemos.map((memo) => (
            <article
              key={memo.time}
              className="rounded-2xl border border-border/65 bg-background/72 px-4 py-3"
            >
              <div className="flex items-center justify-between text-[11px] text-muted-foreground">
                <span>{memo.time}</span>
                <span>...</span>
              </div>
              <p className="mt-2.5 text-sm leading-6 text-foreground">{memo.content}</p>
              <p className="mt-2 text-[11px] text-primary">{memo.tag}</p>
            </article>
          ))}
        </div>
      </div>
    </div>
  );
}
