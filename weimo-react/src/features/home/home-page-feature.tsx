"use client";

import Link from "next/link";
import { m, useReducedMotion } from "framer-motion";
import { ArrowRight, DoorOpen, PenSquare } from "lucide-react";

import { HomeHeroMock } from "@/features/home/components/home-hero-mock";
import { useAuthSession } from "@/features/auth/hooks/use-auth-session";
import { Button } from "@/components/ui/button";
import { pagePrimaryRevealPreset, pageSecondaryRevealPreset } from "@/lib/motion";

export function HomePageFeature() {
  const { hydrated, isAuthenticated } = useAuthSession();
  const loggedIn = hydrated && isAuthenticated;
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

  return (
    <main className="home-root min-h-screen">
      <div className="home-shell">
        <header className="home-nav">
          <Link href="/" className="text-base font-semibold tracking-[-0.03em] text-foreground">
            weimo
          </Link>
          <div className="home-nav-actions">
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
            <h1 className="home-hero-title">
              先记下来，
              <br />
              再慢慢长成答案。
            </h1>
            <p className="home-hero-body">
              weimo 把记录、标记、回看放进同一条流。你只需要写下当下。
            </p>

            <div className="home-hero-actions">
              <Button
                asChild
                size="lg"
                className="home-hero-action-button w-auto justify-center px-4 text-sm lg:px-6 lg:text-base"
              >
                <Link href={loggedIn ? "/me" : "/login"}>
                  {loggedIn ? "进入工作台" : "立即开始"}
                  <ArrowRight />
                </Link>
              </Button>
              {!loggedIn ? (
                <Button
                  asChild
                  size="lg"
                  variant="outline"
                  className="home-hero-action-button w-auto justify-center px-4 text-sm lg:px-6 lg:text-base"
                >
                  <Link href="/register">
                    <PenSquare />
                    创建账号
                  </Link>
                </Button>
              ) : (
                <Button
                  asChild
                  size="lg"
                  variant="outline"
                  className="home-hero-action-button w-auto justify-center px-4 text-sm lg:px-6 lg:text-base"
                >
                  <Link href="/me">
                    <DoorOpen />
                    查看记录流
                  </Link>
                </Button>
              )}
            </div>
          </m.div>

          <m.div {...secondaryMotion} className="home-hero-visual">
            <HomeHeroMock />
          </m.div>
        </section>
      </div>
    </main>
  );
}
