import { useEffect, useState } from "react";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import { type FeatureScope, resolveDefaultFeatureScope } from "@/domain/scope/featureScope";

export function useFeatureScope(
  surface: "skills" | "quality" | "terminal" | "agents" | "vault" | "automations",
  opensIn?: FeatureScope,
) {
  const { activeProjectId, activeProject } = useActiveProject();
  const [scope, setScope] = useState<FeatureScope>(
    () => opensIn ?? resolveDefaultFeatureScope(Boolean(activeProjectId)),
  );

  useEffect(() => {
    if (!activeProjectId && scope === "project") {
      setScope("global");
    }
  }, [activeProjectId, scope]);

  const projectLabel = activeProject?.displayName ?? activeProjectId ?? surface;

  return {
    scope,
    setScope,
    activeProjectId,
    projectLabel,
    canUseProjectScope: Boolean(activeProjectId),
  };
}
