import { useEffect } from "react";

type HealthHighlight = {
  highlightProblems: boolean;
  checkId: string | null;
};

/** Scrolls to the problems that Needs you asked to look at, once they are on the page. */
export function useHealthHighlight(
  ready: boolean,
  { highlightProblems, checkId }: HealthHighlight,
) {
  useEffect(() => {
    if (!ready || (!highlightProblems && !checkId)) {
      return;
    }
    const selector = checkId
      ? `[data-testid="health-problem-${checkId}"]`
      : "[data-health-problem]";
    const first = document.querySelector<HTMLElement>(selector);
    first?.scrollIntoView({ block: "nearest", behavior: "smooth" });
  }, [ready, highlightProblems, checkId]);
}
