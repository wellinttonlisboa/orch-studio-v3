import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";
import { type Terminal, terminalsOf } from "@/domain/terminal/terminal";

export const TERMINALS_KEY = ["terminals"];
/** The name of a terminal follows what works in it. */
const WHILE_SEEN_MS = 2_000;
const WHILE_HIDDEN_MS = 15_000;

/** The terminals to show with a project open, oldest first. */
export function useTerminals(projectId: string | null, seen: boolean): Terminal[] | undefined {
  const { terminal } = useGateways();
  return useQuery({
    queryKey: TERMINALS_KEY,
    refetchInterval: seen ? WHILE_SEEN_MS : WHILE_HIDDEN_MS,
    queryFn: () => terminal.list(),
    select: (all) => terminalsOf(all, projectId),
  }).data;
}
