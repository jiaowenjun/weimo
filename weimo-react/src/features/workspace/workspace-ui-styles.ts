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
