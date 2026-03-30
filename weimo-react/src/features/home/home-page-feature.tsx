"use client";

import Link from "next/link";
import { m, useReducedMotion } from "framer-motion";
import { ArrowRight, DoorOpen, PenSquare } from "lucide-react";

import { HomeHeroMock } from "@/features/home/components/home-hero-mock";
import { useAuthSession } from "@/features/auth/hooks/use-auth-session";
import { Button } from "@/shared/ui/button";
import { pagePrimaryRevealPreset, pageSecondaryRevealPreset } from "@/shared/motion/presets";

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
            weimo · 维摩
          </Link>
        </header>

        <section className="home-hero">
          <m.div {...primaryMotion} className="home-hero-copy">
            <h1 className="home-hero-title">
              微小的记录，
              <br />
              也能清净思绪。
            </h1>
            <p className="home-hero-body">
              以极轻的方式承接每个微小念头，让记录回到清净本心，思绪自然流入答案。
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
