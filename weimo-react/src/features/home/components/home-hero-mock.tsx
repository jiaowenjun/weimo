"use client";

const mockHeat = [
  0, 1, 1, 2, 0, 1, 2, 0, 1, 2, 3, 0, 1, 2, 2, 0, 1, 2, 3, 1, 0, 1, 2, 1, 0,
  1, 2, 3,
];

const mockMemos = [
  {
    time: "09:20",
    content: "当输入足够轻，写作会变成一种自然反应。",
    tag: "#写作",
  },
  {
    time: "13:45",
    content: "标签不是分类学，而是回看的快速入口。",
    tag: "#方法",
  },
  {
    time: "22:08",
    content: "界面越安静，注意力越回到内容本身。",
    tag: "#产品",
  },
];

export function HomeHeroMock() {
  return (
    <div className="home-hero-mock">
      <div className="home-hero-mock-sidebar">
        <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">Flow</p>
        <p className="mt-2 text-lg font-semibold tracking-[-0.03em] text-foreground">weimo</p>
        <p className="mt-1 text-xs text-muted-foreground">记录 · 标记 · 回看</p>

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

        <div className="mt-5 border-t border-border/65 pt-4 text-sm">
          <p className="rounded-lg bg-primary/12 px-3 py-2 font-medium text-primary">全部笔记</p>
          <p className="mt-1 px-3 py-2 text-muted-foreground">今日回看</p>
        </div>
      </div>

      <div className="home-hero-mock-main">
        <div className="flex items-center gap-3 border-b border-border/70 pb-3">
          <div>
            <p className="text-[11px] uppercase tracking-[0.26em] text-muted-foreground">Notebook</p>
            <p className="mt-1 text-base font-semibold tracking-[-0.02em] text-foreground">
              全部笔记
            </p>
          </div>
          <p className="ml-auto rounded-full bg-panel-soft px-3 py-1.5 text-xs text-muted-foreground">
            搜索
          </p>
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
