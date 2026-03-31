import { cva } from "class-variance-authority";

export const workspaceSidebarNavItemVariants = cva(
  "transition-interactive-colors flex min-w-0 w-full items-center rounded-[1rem] px-3 py-2.5 text-sm",
  {
    variants: {
      intent: {
        primary: "",
        secondary: "",
      },
      selected: {
        true: "",
        false: "",
      },
    },
    compoundVariants: [
      {
        intent: "primary",
        selected: false,
        class: "text-foreground hover:bg-accent/70",
      },
      {
        intent: "primary",
        selected: true,
        class:
          "bg-primary text-primary-foreground hover:bg-primary/95 hover:text-primary-foreground",
      },
      {
        intent: "secondary",
        selected: false,
        class: "text-muted-foreground hover:bg-accent/70 hover:text-foreground",
      },
      {
        intent: "secondary",
        selected: true,
        class: "bg-background/80 text-foreground",
      },
    ],
    defaultVariants: {
      intent: "secondary",
      selected: false,
    },
  },
);

export const workspaceSearchFieldShellClassName =
  "flex min-w-0 items-center rounded-full border border-border/70 bg-panel-soft/82 px-3 shadow-[inset_0_1px_0_rgba(255,255,255,0.18)] transition-interactive-colors focus-within:ring-2 focus-within:ring-ring";
