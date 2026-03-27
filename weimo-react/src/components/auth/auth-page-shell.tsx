"use client";

import Link from "next/link";
import { motion } from "framer-motion";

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
    <main className="min-h-screen px-4 sm:px-6">
      <div className="page-shell flex min-h-screen overflow-hidden rounded-[2rem] border border-border/70 bg-panel/88 shadow-soft backdrop-blur">
        <motion.section
          initial={{ opacity: 0, y: 18 }}
          animate={{ opacity: 1, y: 0 }}
          transition={{ duration: 0.45, ease: "easeOut" }}
          className="flex min-h-screen w-full items-center justify-center px-6 py-8 sm:px-8 sm:py-10 lg:px-10"
        >
          <div className="w-full max-w-[28rem]">
            <div className="space-y-2">
              <Link
                href="/"
                className="inline-flex text-lg font-semibold tracking-[-0.04em] text-foreground"
              >
                weimo
              </Link>
              <p className="text-sm leading-6 text-muted-foreground">
                记录、标记、回看。
              </p>
            </div>

            <div className="mt-8 border-t border-border/70 pt-8">
              <div className="space-y-3">
                <h1 className="text-3xl font-semibold tracking-[-0.03em] text-foreground sm:text-[2rem]">
                  {title}
                </h1>
                <p className="text-sm leading-7 text-muted-foreground">{subtitle}</p>
              </div>

              <div className="mt-8">{children}</div>
            </div>
          </div>
        </motion.section>
      </div>
    </main>
  );
}
