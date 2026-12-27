import { useEffect, useState } from "react";

/** The longest wait that a timer takes. */
const LONGEST = 2 ** 31 - 1;

/** Whether a moment came. It turns true by itself when it does. */
export function useReached(unixMs: number | null): boolean {
  const [now, setNow] = useState(Date.now);
  const reached = unixMs !== null && unixMs <= now;
  // biome-ignore lint/correctness/useExhaustiveDependencies: a wait longer than a timer takes begins again
  useEffect(() => {
    if (unixMs === null || reached) {
      return;
    }
    const timer = setTimeout(
      () => setNow(Date.now()),
      Math.min(Math.max(unixMs - Date.now(), 0), LONGEST),
    );
    return () => clearTimeout(timer);
  }, [unixMs, reached, now]);
  return reached;
}
