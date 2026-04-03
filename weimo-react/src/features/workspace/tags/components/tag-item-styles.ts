import { cva } from "class-variance-authority";

export const tagListItemVariants = cva(
  "transition-interactive-colors group flex min-w-0 items-center gap-1 rounded-[1rem] px-2 py-1 text-sm",
  {
    variants: {
      state: {
        default:
          "text-muted-foreground hover:bg-primary/10 hover:text-foreground",
        selected:
          "bg-primary text-primary-foreground hover:bg-primary/95",
        disabled: "cursor-not-allowed text-muted-foreground/50",
      },
    },
    defaultVariants: {
      state: "default",
    },
  },
);

export const tagInlineControlClassName =
  "hover:bg-primary/11 hover:text-foreground data-[state=open]:bg-primary/11 data-[state=open]:text-foreground";

/** 选中行（主题色底）上的「更多」按钮 */
export const tagInlineControlOnPrimaryClassName =
  "text-primary-foreground/85 hover:bg-primary-foreground/15 hover:text-primary-foreground data-[state=open]:bg-primary-foreground/15 data-[state=open]:text-primary-foreground";

export const tagExpanderButtonVariants = cva(
  "transition-interactive-colors flex h-7 w-7 shrink-0 items-center justify-center rounded-full",
  {
    variants: {
      row: {
        default:
          "text-muted-foreground hover:bg-primary/11 hover:text-foreground",
        selected:
          "text-primary-foreground/85 hover:bg-primary-foreground/15 hover:text-primary-foreground",
      },
    },
    defaultVariants: {
      row: "default",
    },
  },
);

export const tagStaticIconVariants = cva(
  "flex h-7 w-7 shrink-0 items-center justify-center",
  {
    variants: {
      row: {
        default: "text-muted-foreground",
        selected: "text-primary-foreground/85",
      },
    },
    defaultVariants: {
      row: "default",
    },
  },
);
