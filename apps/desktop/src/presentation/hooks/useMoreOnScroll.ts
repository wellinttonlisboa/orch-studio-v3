import { type RefObject, useEffect, useRef, useState } from "react";

const STEP = 20;

type MoreOnScroll = {
  /** How many rows to draw. */
  shown: number;
  hasMore: boolean;
  /** Goes on an element after the last row. */
  endRef: RefObject<HTMLDivElement | null>;
  showMore: () => void;
};

/** Draws a long list little by little, a step more each time that its end comes near. */
export function useMoreOnScroll(total: number): MoreOnScroll {
  const [wanted, setWanted] = useState(STEP);
  const endRef = useRef<HTMLDivElement>(null);
  const shown = Math.min(wanted, total);
  const hasMore = shown < total;
  useEffect(() => {
    const end = endRef.current;
    if (!hasMore || !end || typeof IntersectionObserver === "undefined") {
      return;
    }
    // Made again after each step: an end that is still in sight asks for one more.
    const observer = new IntersectionObserver(
      ([entry]) => {
        if (entry?.isIntersecting) {
          setWanted(shown + STEP);
        }
      },
      { rootMargin: "120px" },
    );
    observer.observe(end);
    return () => observer.disconnect();
  }, [shown, hasMore]);
  return { shown, hasMore, endRef, showMore: () => setWanted(shown + STEP) };
}
