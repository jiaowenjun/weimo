import { cva } from "class-variance-authority";

export const smallIconButtonVariants = cva(
  "transition-interactive-colors h-8 w-8 shrink-0 rounded-[0.85rem] text-muted-foreground",
  {
    variants: {
      tone: {
        default: "hover:bg-accent/80 hover:text-foreground",
        active: "bg-background text-foreground hover:bg-background",
      },
      visibility: {
        always: "",
        reveal: "hover-reveal-target",
      },
    },
    compoundVariants: [
      {
        tone: "active",
        visibility: "reveal",
        class: "group-hover:bg-background group-hover:text-foreground",
      },
    ],
    defaultVariants: {
      tone: "default",
      visibility: "always",
    },
  },
);

export const inlineIconButtonVariants = cva(
  "transition-interactive-colors flex shrink-0 items-center justify-center rounded-full",
  {
    variants: {
      size: {
        sm: "h-6 w-6",
        md: "h-7 w-7",
      },
      state: {
        default: "text-muted-foreground hover:bg-accent/70 hover:text-foreground",
        muted: "text-muted-foreground/60 hover:text-muted-foreground",
        selected: "bg-background/70 text-foreground",
      },
    },
    defaultVariants: {
      size: "md",
      state: "default",
    },
  },
);

export const pillButtonVariants = cva(
  "transition-interactive-colors inline-flex min-w-0 max-w-full items-center gap-2 rounded-full",
  {
    variants: {
      size: {
        sm: "px-3 py-1 text-xs",
        md: "px-3 py-1.5 text-sm",
      },
      surface: {
        muted:
          "border border-border/60 bg-panel text-muted-foreground hover:bg-accent/80 hover:text-foreground",
        soft: "bg-panel-soft text-foreground hover:bg-accent/80 hover:text-foreground",
      },
    },
    defaultVariants: {
      size: "md",
      surface: "soft",
    },
  },
);

export const segmentedControlGroupVariants = cva(
  "min-w-0 gap-1 rounded-full bg-panel-soft/76 p-1",
  {
    variants: {
      width: {
        auto: "inline-grid",
        full: "grid w-full",
      },
    },
    defaultVariants: {
      width: "auto",
    },
  },
);

export const segmentedControlItemVariants = cva(
  "transition-interactive flex min-w-0 items-center justify-center gap-1.5 rounded-full font-medium",
  {
    variants: {
      size: {
        sm: "px-2 py-2 text-xs sm:px-3",
        md: "px-3 py-2 text-sm",
        icon: "h-7 min-w-7 px-1 text-xs",
      },
      state: {
        default: "text-muted-foreground hover:text-foreground",
        selected: "bg-background/84 text-foreground shadow-sm",
      },
    },
    defaultVariants: {
      size: "sm",
      state: "default",
    },
  },
);
