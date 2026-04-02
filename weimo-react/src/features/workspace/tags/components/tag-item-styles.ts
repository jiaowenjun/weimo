import { cva } from "class-variance-authority";

export const tagListItemVariants = cva(
  "transition-interactive-colors group flex min-w-0 items-center gap-1 rounded-[1rem] px-2 py-1 text-sm",
  {
    variants: {
      state: {
        default:
          "text-muted-foreground hover:bg-primary/10 hover:text-foreground",
        selected: "bg-background text-foreground",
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

export const tagExpanderButtonClassName =
  "transition-interactive-colors flex h-7 w-7 shrink-0 items-center justify-center rounded-full text-muted-foreground hover:bg-primary/11 hover:text-foreground";

export const tagStaticIconClassName =
  "flex h-7 w-7 shrink-0 items-center justify-center text-muted-foreground";
