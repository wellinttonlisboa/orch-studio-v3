import { useQuery } from "@tanstack/react-query";
import { useEffect, useState } from "react";
import { useGateways } from "@/application/gateways";

/** Whoever types a path stops for this long at its end. */
const PAUSE_MS = 300;

/** Looks at a folder as soon as its path is there. What it tells is always of that path. */
export function useFolderAnalysis(path: string) {
  const { project } = useGateways();
  const wanted = path.trim();
  const [settled, setSettled] = useState(wanted);
  useEffect(() => {
    const timer = setTimeout(() => setSettled(wanted), PAUSE_MS);
    return () => clearTimeout(timer);
  }, [wanted]);
  const { data, error } = useQuery({
    queryKey: ["folder-analysis", project.kind, settled],
    enabled: settled !== "",
    queryFn: () => project.analyzeProject(settled),
    // The folder may have changed since the last time.
    gcTime: 0,
  });
  return settled === wanted && wanted
    ? { analysis: data ?? null, error }
    : { analysis: null, error: null };
}
