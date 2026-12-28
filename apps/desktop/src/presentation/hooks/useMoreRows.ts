import { useState } from "react";

const STEP = 20;

type MoreRows = {
  /** How many rows to draw. */
  shown: number;
  total: number;
  /** How many the next step brings. */
  next: number;
  showMore: () => void;
};

/** Draws a long list a step at a time, when the person asks for more. */
export function useMoreRows(total: number): MoreRows {
  const [wanted, setWanted] = useState(STEP);
  const shown = Math.min(wanted, total);
  const next = Math.min(STEP, total - shown);
  return { shown, total, next, showMore: () => setWanted(shown + STEP) };
}
