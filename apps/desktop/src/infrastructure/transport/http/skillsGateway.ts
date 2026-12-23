import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SkillDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import { mapSkill, toSkillDto } from "@/infrastructure/transport/mappers/skillsMapper";

function base(projectId: string, baseUrl: string) {
  return apiUrl(`/api/projects/${encodeURIComponent(projectId)}/skills`, baseUrl);
}

export function createHttpSkillsGateway(
  kind: TransportKind,
  baseUrl = resolveApiBaseUrl(),
): SkillsGateway {
  return {
    kind,
    async listSkills(projectId) {
      const dtos = await getJson<SkillDto[]>(base(projectId, baseUrl));
      return dtos.map(mapSkill);
    },
    async getSkill(projectId, slug) {
      const dto = await getJson<SkillDto>(
        apiUrl(
          `/api/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(slug)}`,
          baseUrl,
        ),
      );
      return mapSkill(dto);
    },
    async saveSkill(projectId, skill) {
      const path = base(projectId, baseUrl);
      await putJson(path, { ...toSkillDto(skill) });
      const dto = await getJson<SkillDto>(
        apiUrl(
          `/api/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(skill.slug)}`,
          baseUrl,
        ),
      );
      return mapSkill(dto);
    },
    async deleteSkill(projectId, slug) {
      await deleteJson(
        apiUrl(
          `/api/projects/${encodeURIComponent(projectId)}/skills/${encodeURIComponent(slug)}`,
          baseUrl,
        ),
      );
    },
  };
}
