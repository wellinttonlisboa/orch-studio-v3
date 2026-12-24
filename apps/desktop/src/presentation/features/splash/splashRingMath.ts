import { APP_BOOTSTRAP_STEPS } from "@/application/bootstrap/bootstrapSteps";

export const RING_STROKE = 3;

export type RingSize = {
  ring: number;
  mark: number;
};

export const RING_DESKTOP: RingSize = { ring: 152, mark: 96 };
export const RING_TOUCH: RingSize = { ring: 132, mark: 80 };

const MARK_CORNER_RATIO = 186 / 824;

export function markCornerReach(mark: number): number {
  const corner = mark * MARK_CORNER_RATIO;
  return (mark / 2 - corner) * Math.SQRT2 + corner;
}

export function ringInnerRadius(ring: number): number {
  return ring / 2 - RING_STROKE;
}

export function ringClearance(size: RingSize): number {
  return ringInnerRadius(size.ring) - markCornerReach(size.mark);
}

/**
 * Share of the ring that is filled. While booting, the active step counts as reached; on failure only finished steps count.
 */
export function ringPercent(stepIndex: number, failed: boolean): number {
  const total = APP_BOOTSTRAP_STEPS.length;
  const reached = failed ? stepIndex : stepIndex + 1;
  return (Math.max(0, Math.min(reached, total)) * 100) / total;
}
