"use client";

import * as React from "react";
import * as DialogPrimitive from "@radix-ui/react-dialog";
import { AnimatePresence, m } from "framer-motion";
import { X } from "lucide-react";
import { cva, type VariantProps } from "class-variance-authority";

import {
  createSheetSlidePreset,
  overlayFadePreset,
  type MotionPreset,
} from "@/shared/motion/presets";
import { cn } from "@/infra/utils/cn";

const SheetOpenContext = React.createContext(false);

function useSheetOpen() {
  return React.useContext(SheetOpenContext);
}

type SheetProps = React.ComponentPropsWithoutRef<typeof DialogPrimitive.Root>;

function Sheet({
  children,
  defaultOpen = false,
  onOpenChange,
  open: openProp,
  ...props
}: SheetProps) {
  const isControlled = openProp !== undefined;
  const [uncontrolledOpen, setUncontrolledOpen] = React.useState(defaultOpen);
  const open = isControlled ? openProp : uncontrolledOpen;

  function handleOpenChange(nextOpen: boolean) {
    if (!isControlled) {
      setUncontrolledOpen(nextOpen);
    }

    onOpenChange?.(nextOpen);
  }

  return (
    <SheetOpenContext.Provider value={open}>
      <DialogPrimitive.Root open={open} onOpenChange={handleOpenChange} {...props}>
        {children}
      </DialogPrimitive.Root>
    </SheetOpenContext.Provider>
  );
}

const SheetTrigger = DialogPrimitive.Trigger;
const SheetClose = DialogPrimitive.Close;
const SheetPortal = DialogPrimitive.Portal;

const sheetVariants = cva("fixed z-50 gap-4 bg-panel p-6 shadow-pane", {
  variants: {
    side: {
      top: "inset-x-0 top-0 border-b border-border",
      bottom: "inset-x-0 bottom-0 border-t border-border",
      left: "inset-y-0 left-0 h-dvh max-h-dvh w-[min(88vw,22rem)] border-r border-border",
      right: "inset-y-0 right-0 h-dvh max-h-dvh w-[min(88vw,22rem)] border-l border-border",
    },
  },
  defaultVariants: {
    side: "right",
  },
});

interface SheetContentProps
  extends React.ComponentPropsWithoutRef<typeof DialogPrimitive.Content>,
    VariantProps<typeof sheetVariants> {
  hideCloseButton?: boolean;
  motionPreset?: MotionPreset;
}

const SheetContent = React.forwardRef<
  React.ElementRef<typeof DialogPrimitive.Content>,
  SheetContentProps
>(({ side = "right", className, children, hideCloseButton = false, motionPreset, ...props }, ref) => {
  const open = useSheetOpen();
  const resolvedSide = side ?? "right";
  const sheetPreset = motionPreset ?? createSheetSlidePreset(resolvedSide);

  return (
    <SheetPortal forceMount>
      <AnimatePresence initial={false}>
        {open ? (
          <React.Fragment>
            <DialogPrimitive.Overlay forceMount asChild>
              <m.div
                initial={overlayFadePreset.initial}
                animate={overlayFadePreset.animate}
                exit={overlayFadePreset.exit}
                transition={overlayFadePreset.transition}
                className="fixed inset-0 z-50 bg-black/40 backdrop-blur-sm"
              />
            </DialogPrimitive.Overlay>
            <DialogPrimitive.Content forceMount asChild {...props}>
              <m.div
                ref={ref}
                initial={sheetPreset.initial}
                animate={sheetPreset.animate}
                exit={sheetPreset.exit}
                transition={sheetPreset.transition}
                className={cn(sheetVariants({ side: resolvedSide }), className)}
              >
                {children}
                {hideCloseButton ? null : (
                  <DialogPrimitive.Close className="transition-interactive absolute right-4 top-4 rounded-full p-2 text-muted-foreground hover:bg-accent hover:text-foreground">
                    <X className="h-4 w-4" />
                    <span className="sr-only">关闭</span>
                  </DialogPrimitive.Close>
                )}
              </m.div>
            </DialogPrimitive.Content>
          </React.Fragment>
        ) : null}
      </AnimatePresence>
    </SheetPortal>
  );
});
SheetContent.displayName = DialogPrimitive.Content.displayName;

const SheetHeader = ({
  className,
  ...props
}: React.HTMLAttributes<HTMLDivElement>) => (
  <div className={cn("flex flex-col space-y-2 text-left", className)} {...props} />
);
SheetHeader.displayName = "SheetHeader";

const SheetTitle = React.forwardRef<
  React.ElementRef<typeof DialogPrimitive.Title>,
  React.ComponentPropsWithoutRef<typeof DialogPrimitive.Title>
>(({ className, ...props }, ref) => (
  <DialogPrimitive.Title
    ref={ref}
    className={cn("text-lg font-semibold text-foreground", className)}
    {...props}
  />
));
SheetTitle.displayName = DialogPrimitive.Title.displayName;

const SheetDescription = React.forwardRef<
  React.ElementRef<typeof DialogPrimitive.Description>,
  React.ComponentPropsWithoutRef<typeof DialogPrimitive.Description>
>(({ className, ...props }, ref) => (
  <DialogPrimitive.Description
    ref={ref}
    className={cn("text-sm text-muted-foreground", className)}
    {...props}
  />
));
SheetDescription.displayName = DialogPrimitive.Description.displayName;

export {
  Sheet,
  SheetClose,
  SheetContent,
  SheetDescription,
  SheetHeader,
  SheetTitle,
  SheetTrigger,
};
