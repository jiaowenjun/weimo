"use client";

import Link from "next/link";
import { m, useReducedMotion } from "framer-motion";
import { ArrowRight, DoorOpen, PenSquare } from "lucide-react";

import { HomeHeroMock } from "@/components/home/home-hero-mock";
import { Button } from "@/components/ui/button";
import {
  motionEase,
  pagePrimaryRevealPreset,
  pageSecondaryRevealPreset,
} from "@/lib/motion";
import { useAuthStore } from "@/store/auth-store";

export function HomePage() {
  const hydrated = useAuthStore((state) => state.hydrated);
  const accessToken = useAuthStore((state) => state.accessToken);
  const loggedIn = hydrated && Boolean(accessToken);
  const reduceMotion = useReducedMotion();

  const primaryMotion = reduceMotion
    ? { initial: false as const }
    : {
        initial: pagePrimaryRevealPreset.initial,
        animate: pagePrimaryRevealPreset.animate,
        transition: pagePrimaryRevealPreset.transition,
      };

  const secondaryMotion = reduceMotion
    ? { initial: false as const }
    : {
        initial: pageSecondaryRevealPreset.initial,
        animate: pageSecondaryRevealPreset.animate,
        transition: pageSecondaryRevealPreset.transition,
      };

  const supportMotion = reduceMotion
    ? { initial: false as const }
    : {
        initial: { opacity: 0, y: 16 },
        animate: { opacity: 1, y: 0 },
        transition: {
          duration: 0.42,
          delay: 0.16,
          ease: motionEase.emphasized,
        },
      };

  const ctaMotion = reduceMotion
    ? { initial: false as const }
    : {
        initial: { opacity: 0, y: 14 },
        animate: { opacity: 1, y: 0 },
        transition: {
          duration: 0.42,
          delay: 0.22,
          ease: motionEase.emphasized,
        },
      };

  return (
    <main className="home-root min-h-screen">
      <div className="home-shell">
        <header className="home-nav">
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
              <Link href={loggedIn ? "/me" : "/login"}>{loggedIn ? "进入应用" : "登录"}</Link>
            </Button>
          </div>
        </header>

        <section className="home-hero">
          <m.div {...primaryMotion} className="home-hero-copy">
            <p className="text-xs uppercase tracking-[0.34em] text-muted-foreground">Weimo Notes</p>
            <h1 className="mt-5 font-serif text-5xl leading-[0.94] tracking-[-0.048em] text-foreground sm:text-6xl">
              先记下来，
              <br />
              再慢慢长成答案。
            </h1>
            <p className="mt-6 max-w-[28rem] text-base leading-8 text-muted-foreground">
              weimo 把记录、标记、回看放进同一条流。你只需要写下当下。
            </p>

            <div className="mt-8 flex flex-wrap items-center gap-3">
              <Button asChild size="lg">
                <Link href={loggedIn ? "/me" : "/login"}>
                  {loggedIn ? "进入工作台" : "立即开始"}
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
                    查看记录流
                  </Link>
                </Button>
              )}
            </div>

            <p className="home-hero-note mt-8 text-sm text-muted-foreground">
              不需要先整理，也不需要先分类。先写，后面再说。
            </p>
          </m.div>

          <m.div {...secondaryMotion} className="home-hero-visual">
            <HomeHeroMock />
          </m.div>
        </section>

        <m.section {...supportMotion} className="home-support">
          <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">How It Works</p>
          <div className="home-support-grid">
            <article className="home-support-item">
              <p className="home-support-index">01</p>
              <h2 className="home-support-title">记录</h2>
              <p className="home-support-text">想到就写，一条一条放进记录流。</p>
            </article>

            <article className="home-support-item">
              <p className="home-support-index">02</p>
              <h2 className="home-support-title">标记</h2>
              <p className="home-support-text">用最少的标签，给未来的自己留入口。</p>
            </article>

            <article className="home-support-item">
              <p className="home-support-index">03</p>
              <h2 className="home-support-title">回看</h2>
              <p className="home-support-text">通过时间和热力，重新看见你在想什么。</p>
            </article>
          </div>
        </m.section>

        <m.section {...ctaMotion} className="home-final-cta">
          <div className="home-final-cta-inner">
            <div>
              <p className="text-xs uppercase tracking-[0.28em] text-muted-foreground">Start Today</p>
              <h2 className="mt-4 font-serif text-4xl leading-[1.02] tracking-[-0.04em] text-foreground sm:text-5xl">
                把每个念头留住，
                <br />
                再决定它去哪。
              </h2>
            </div>

            <div className="mt-7 flex flex-wrap items-center gap-3">
              <Button asChild size="lg">
                <Link href={loggedIn ? "/me" : "/login"}>
                  {loggedIn ? "继续记录" : "登录开始"}
                  <ArrowRight />
                </Link>
              </Button>
              {!loggedIn ? (
                <Button asChild size="lg" variant="outline">
                  <Link href="/register">免费注册</Link>
                </Button>
              ) : null}
            </div>
          </div>
        </m.section>
      </div>
    </main>
  );
}
