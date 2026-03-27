"use client";

import { useEffect, useState } from "react";

import { useThemeStore } from "@/features/preferences/store/theme.store";

export function useResolvedTheme() {
  const theme = useThemeStore((state) => state.theme);
  const [resolvedTheme, setResolvedTheme] = useState<"light" | "dark">("light");

  useEffect(() => {
    const media = window.matchMedia("(prefers-color-scheme: dark)");

    const updateTheme = () => {
      setResolvedTheme(
        theme === "system" ? (media.matches ? "dark" : "light") : theme,
      );
    };

    updateTheme();
    media.addEventListener("change", updateTheme);

    return () => {
      media.removeEventListener("change", updateTheme);
    };
  }, [theme]);

  return resolvedTheme;
}
