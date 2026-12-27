import { useCallback } from "react";
import { useGateways } from "@/application/gateways";

/** Tells which files may have a credential inside. When nobody can tell, all of them may. */
export function useNamesWithSecrets(): (names: string[]) => Promise<string[]> {
  const { projectFiles } = useGateways();
  return useCallback(
    async (names) =>
      names.length === 0 ? [] : projectFiles.namesWithSecrets(names).catch(() => names),
    [projectFiles],
  );
}
