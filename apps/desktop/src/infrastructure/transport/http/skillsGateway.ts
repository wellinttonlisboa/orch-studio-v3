import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import type { SkillCatalogDto, SkillDto } from "@/infrastructure/generated/bindings";
import {
  apiUrl,
  deleteJson,
  getJson,
  putJson,
  resolveApiBaseUrl,
} from "@/infrastructure/transport/http/client";
import {
  mapSkill,
  mapSkillCatalog,
  toSkillDto,
} from "@/infrastructure/transport/mappers/skillsMapper";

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
      return mapSkillCatalog(await getJson<SkillCatalogDto>(base(projectId, baseUrl)));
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
      const dto = await putJson<SkillDto>(path, { ...toSkillDto(skill) });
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
    async listGlobalSkills() {
      return mapSkillCatalog(await getJson<SkillCatalogDto>(apiUrl("/api/global/skills", baseUrl)));
    },
    async getGlobalSkill(slug) {
      const dto = await getJson<SkillDto>(
        apiUrl(`/api/global/skills/${encodeURIComponent(slug)}`, baseUrl),
      );
      return mapSkill(dto);
    },
    async saveGlobalSkill(skill) {
      const dto = await putJson<SkillDto>(apiUrl("/api/global/skills", baseUrl), {
        ...toSkillDto(skill),
      });
      return mapSkill(dto);
    },
    async deleteGlobalSkill(slug) {
      await deleteJson(apiUrl(`/api/global/skills/${encodeURIComponent(slug)}`, baseUrl));
    },
  };
}
