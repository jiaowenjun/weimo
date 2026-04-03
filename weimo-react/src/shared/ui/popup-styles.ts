import { cva } from "class-variance-authority";

export const popupSurfaceVariants = cva(
  "popup-animate z-50 overflow-hidden border border-border/70 bg-panel/96 text-panel-foreground shadow-pane backdrop-blur-sm",
  {
    variants: {
      kind: {
        menu: "min-w-[10rem] rounded-[1.35rem] p-1.5",
        form: "rounded-[1.6rem] p-4",
        suggestion: "w-max max-w-[20rem] rounded-[1.35rem]",
      },
    },
    defaultVariants: {
      kind: "menu",
    },
  },
);

export const popupMenuItemVariants = cva(
  "transition-interactive-colors relative flex min-h-10 cursor-default select-none items-center gap-2 rounded-[1rem] px-3 py-2 text-sm outline-none data-[disabled]:pointer-events-none data-[disabled]:opacity-50 [&_svg]:pointer-events-none [&_svg]:size-4 [&_svg]:shrink-0",
  {
    variants: {
      tone: {
        default:
          "focus:bg-accent focus:text-foreground data-[highlighted]:bg-accent data-[highlighted]:text-foreground",
        destructive:
          "text-destructive focus:bg-destructive/10 focus:text-destructive data-[highlighted]:bg-destructive/10 data-[highlighted]:text-destructive",
      },
    },
    defaultVariants: {
      tone: "default",
    },
  },
);

export const popupListItemVariants = cva(
  "transition-interactive-colors flex min-h-10 w-full items-center justify-between gap-3 rounded-[1rem] px-3 py-2 text-left text-sm",
  {
    variants: {
      state: {
        default:
          "text-muted-foreground hover:bg-accent/70 hover:text-foreground",
        selected: "bg-primary/10 text-foreground",
      },
    },
    defaultVariants: {
      state: "default",
    },
  },
);

export const popupIconTriggerVariants = cva(
  "transition-interactive-colors h-8 w-8 rounded-[0.85rem] text-muted-foreground hover:bg-accent/80 hover:text-foreground",
  {
    variants: {
      visibility: {
        always: "",
        reveal: "hover-reveal-target",
      },
    },
    defaultVariants: {
      visibility: "always",
    },
  },
);

export const popupLabelClassName =
  "px-3 py-1.5 text-xs font-medium text-muted-foreground";

export const popupEyebrowClassName =
  "border-b border-border/70 px-3 py-2 text-[11px] font-medium uppercase tracking-[0.18em] text-muted-foreground";

export const popupTitleRowClassName =
  "flex items-start justify-between gap-3";

export const popupTitleClassName = "text-sm font-medium text-foreground";

export const popupClearActionClassName =
  "transition-interactive-colors text-xs text-muted-foreground hover:text-foreground";

export const popupMetaClassName =
  "shrink-0 text-xs text-muted-foreground tabular-nums";

export const popupChipVariants = cva(
  "transition-interactive inline-flex items-center justify-center whitespace-nowrap rounded-full px-3 py-1.5 text-xs font-medium focus-visible:outline-none focus-visible:ring-2 focus-visible:ring-ring disabled:pointer-events-none disabled:opacity-50",
  {
    variants: {
      state: {
        default:
          "bg-panel-soft text-muted-foreground hover:bg-accent/70 hover:text-foreground",
        selected: "bg-background text-foreground shadow-sm hover:bg-background",
      },
    },
    defaultVariants: {
      state: "default",
    },
  },
);

export const popupChipClassName = popupChipVariants();

export const popupInsetSummaryClassName =
  "rounded-[1.2rem] bg-background/74 px-4 py-3 text-sm text-muted-foreground";
