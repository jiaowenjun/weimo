"use client";

import type { ReactNode } from "react";

import { ModalTopBar, type ModalTopBarAction } from "@/shared/ui/modal-top-bar";

interface ModalSurfaceChromeProps {
  title: ReactNode;
  description?: ReactNode;
  /** When omitted, the title bar omits the close (X) control. */
  onClose?: () => void;
  topBarAction?: ModalTopBarAction;
  /** 覆盖标题栏关闭/确认图标的样式；默认使用移动端带边框样式 */
  topBarIconButtonClassName?: string;
  bodyClassName?: string;
  children: ReactNode;
}

export function ModalSurfaceChrome({
  title,
  description,
  onClose,
  topBarAction,
  topBarIconButtonClassName,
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
        iconButtonClassName={topBarIconButtonClassName}
      />
      {description}
      {body}
    </>
  );
}
