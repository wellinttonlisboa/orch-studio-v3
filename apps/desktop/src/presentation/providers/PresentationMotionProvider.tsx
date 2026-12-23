import { MotionConfig } from "motion/react";
import type { ReactNode } from "react";

export function PresentationMotionProvider({ children }: { children: ReactNode }) {
  return <MotionConfig reducedMotion="user">{children}</MotionConfig>;
}
