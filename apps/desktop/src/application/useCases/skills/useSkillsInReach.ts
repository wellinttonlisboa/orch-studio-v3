import { useQuery } from "@tanstack/react-query";
import { useGateways } from "@/application/gateways";

/** Skills that an agent of a project can follow: one of the project replaces the one of the computer. */
export function useSkillsInReach(projectId: string, enabled: boolean) {
  const { skills } = useGateways();
  return useQuery({
    queryKey: ["skills-in-reach", projectId],
    enabled,
    queryFn: async () => {
      const [own, global] = await Promise.all([
        skills.listSkills(projectId),
        skills.listGlobalSkills(),
      ]);
      const names = new Set(own.map((skill) => skill.slug));
      return [...own, ...global.filter((skill) => !names.has(skill.slug))];
    },
  });
}
