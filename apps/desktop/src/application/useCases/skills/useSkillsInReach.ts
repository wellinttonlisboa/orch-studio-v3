import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/**
 * Skills that an agent can follow in a project, where one of the project replaces the one of the
 * computer, or in any of them when there is no project.
 */
export function useSkillsInReach(projectId: string | null, enabled: boolean) {
  const { skills } = useGateways();
  return useQuery({
    queryKey: ["skills", "in-reach", projectId],
    enabled,
    queryFn: async () => {
      const found = await (projectId ? skills.listSkills(projectId) : skills.listGlobalSkills());
      return found.skills;
    },
  });
}
