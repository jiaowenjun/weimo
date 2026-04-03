"use client";

import type { ReactNode } from "react";

import { ModalTopBar, type ModalTopBarAction } from "@/shared/ui/modal-top-bar";

interface ModalSurfaceChromeProps {
  title: ReactNode;
  description?: ReactNode;
  onClose: () => void;
  topBarAction?: ModalTopBarAction;
  bodyClassName?: string;
  children: ReactNode;
}

export function ModalSurfaceChrome({
  title,
  description,
  onClose,
  topBarAction,
  bodyClassName,
  children,
}: ModalSurfaceChromeProps) {
  const body = bodyClassName ? <div className={bodyClassName}>{children}</div> : children;

  return (
    <>
      <ModalTopBar
        onClose={onClose}
        action={topBarAction}
        title={title}
      />
      {description}
      {body}
    </>
  );
}
