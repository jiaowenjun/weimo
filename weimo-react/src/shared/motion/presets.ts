import type { Transition } from "framer-motion";

type MotionValue = number | string;
type MotionValues = Record<string, MotionValue>;
type SheetSide = "top" | "right" | "bottom" | "left";

export interface MotionPreset {
  initial: MotionValues;
  animate: MotionValues;
  exit?: MotionValues;
  transition: Transition;
}

export const motionDuration = {
  micro: 0.16,
  panel: 0.22,
  modal: 0.34,
  screen: 0.4,
} as const;

export const motionDistance = {
  xs: 8,
  sm: 14,
  md: 20,
  lg: 24,
} as const;

export const motionEase = {
  standard: [0.22, 1, 0.36, 1],
  emphasized: [0.16, 1, 0.3, 1],
  exit: [0.4, 0, 1, 1],
} as const satisfies Record<string, Transition["ease"]>;

export const motionTransition = {
  micro: {
    duration: motionDuration.micro,
    ease: motionEase.standard,
  } satisfies Transition,
  panel: {
    duration: motionDuration.panel,
    ease: motionEase.standard,
  } satisfies Transition,
  modal: {
    duration: motionDuration.modal,
    ease: motionEase.emphasized,
  } satisfies Transition,
  screen: {
    duration: motionDuration.screen,
    ease: motionEase.emphasized,
  } satisfies Transition,
} as const;

function createFadeUpPreset({
  delay = 0,
  distance = motionDistance.md,
  duration = motionDuration.screen,
}: {
  delay?: number;
  distance?: number;
  duration?: number;
} = {}): MotionPreset {
  return {
    initial: { opacity: 0, y: distance },
    animate: { opacity: 1, y: 0 },
    exit: { opacity: 0, y: Math.round(distance * 0.55) },
    transition: {
      duration,
      delay,
      ease: motionEase.emphasized,
    },
  };
}

function createFadeScalePreset({
  delay = 0,
  distance = motionDistance.sm,
  duration = motionDuration.screen,
  scaleFrom = 0.985,
}: {
  delay?: number;
  distance?: number;
  duration?: number;
  scaleFrom?: number;
} = {}): MotionPreset {
  return {
    initial: { opacity: 0, y: distance, scale: scaleFrom },
    animate: { opacity: 1, y: 0, scale: 1 },
    exit: { opacity: 0, y: Math.round(distance * 0.5), scale: scaleFrom },
    transition: {
      duration,
      delay,
      ease: motionEase.emphasized,
    },
  };
}

function createOpacityPreset({
  delay = 0,
  duration = motionDuration.modal,
}: {
  delay?: number;
  duration?: number;
} = {}): MotionPreset {
  return {
    initial: { opacity: 0 },
    animate: { opacity: 1 },
    exit: { opacity: 0 },
    transition: {
      duration,
      delay,
      ease: motionEase.standard,
    },
  };
}

function createCollapsePreset({
  delay = 0,
  duration = motionDuration.panel,
}: {
  delay?: number;
  duration?: number;
} = {}): MotionPreset {
  return {
    initial: { height: 0, opacity: 0 },
    animate: { height: "auto", opacity: 1 },
    exit: { height: 0, opacity: 0 },
    transition: {
      duration,
      delay,
      ease: motionEase.standard,
    },
  };
}

export const pagePrimaryRevealPreset = createFadeUpPreset({
  distance: motionDistance.lg,
  duration: motionDuration.screen,
});

export const pageSecondaryRevealPreset = createFadeScalePreset({
  delay: 0.08,
  distance: motionDistance.sm,
  duration: motionDuration.screen + 0.02,
});

export const filterRevealPreset = createFadeUpPreset({
  distance: motionDistance.xs,
  duration: motionDuration.panel,
});

export const overlayFadePreset = createOpacityPreset({
  duration: 0.3,
});

export const dialogContentPreset = createFadeScalePreset({
  distance: motionDistance.sm,
  duration: motionDuration.modal,
});

export const completionPanelPreset = createFadeScalePreset({
  distance: motionDistance.xs,
  duration: motionDuration.panel,
});

export const collapsePreset = createCollapsePreset();

export function createSheetSlidePreset(side: SheetSide): MotionPreset {
  const isHorizontal = side === "left" || side === "right";
  const axis = isHorizontal ? "x" : "y";
  const direction = side === "left" || side === "top" ? -1 : 1;
  const offset = motionDistance.lg * direction;

  return {
    initial: {
      opacity: 0,
      [axis]: offset,
    },
    animate: {
      opacity: 1,
      [axis]: 0,
    },
    exit: {
      opacity: 0,
      [axis]: Math.round(offset * 0.65),
    },
    transition: {
      duration: motionDuration.modal,
      ease: motionEase.emphasized,
    },
  };
}

/** Full-width slide for drawer-style sheets (e.g. workspace sidebar); matches desktop panel duration. */
export function createSidebarSheetPreset(side: SheetSide): MotionPreset {
  const isHorizontal = side === "left" || side === "right";
  const axis = isHorizontal ? "x" : "y";
  const offset = side === "left" || side === "top" ? "-100%" : "100%";

  return {
    initial: { [axis]: offset },
    animate: { [axis]: 0 },
    exit: { [axis]: offset },
    transition: {
      duration: motionDuration.panel,
      ease: motionEase.emphasized,
    },
  };
}
