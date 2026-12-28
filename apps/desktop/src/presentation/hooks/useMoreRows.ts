import { useState } from "react";

const STEP = 20;

export type MoreRows = {
  /** How many rows to draw. */
  shown: number;
  total: number;
  /** How many the next step brings. */
  next: number;
  showMore: () => void;
};

/** How many rows the person asked for, for a list that comes a step at a time from the server. */
export function useWantedRows(first: number, step: number) {
  const [wanted, setWanted] = useState(first);
  return {
    wanted,
    rowsOf: (total: number): MoreRows => {
      const shown = Math.min(wanted, total);
      const next = Math.min(step, total - shown);
      return { shown, total, next, showMore: () => setWanted(shown + step) };
    },
  };
}

/** Draws a long list a step at a time, when the person asks for more. */
export function useMoreRows(total: number, first = STEP, step = first): MoreRows {
  return useWantedRows(first, step).rowsOf(total);
}
