import type { SkillsGateway } from "@/application/ports/skillsGateway";
import type { TransportKind } from "@/application/ports/systemGateway";
import { commands } from "@/infrastructure/generated/bindings";
import { mapSkill, toSkillDto } from "@/infrastructure/transport/mappers/skillsMapper";

export function createTauriSkillsGateway(kind: TransportKind): SkillsGateway {
  return {
    kind,
    async listSkills(projectId) {
      const dtos = await commands.listSkills(projectId);
      return dtos.map(mapSkill);
    },
    async getSkill(projectId, slug) {
      const dto = await commands.getSkill(projectId, slug);
      return mapSkill(dto);
    },
    async saveSkill(projectId, skill) {
      const dto = await commands.saveSkill(projectId, toSkillDto(skill));
      return mapSkill(dto);
    },
    async deleteSkill(projectId, slug) {
      await commands.deleteSkill(projectId, slug);
    },
    async listGlobalSkills() {
      const dtos = await commands.listGlobalSkills();
      return dtos.map(mapSkill);
    },
    async getGlobalSkill(slug) {
      const dto = await commands.getGlobalSkill(slug);
      return mapSkill(dto);
    },
    async saveGlobalSkill(skill) {
      const dto = await commands.saveGlobalSkill(toSkillDto(skill));
      return mapSkill(dto);
    },
    async deleteGlobalSkill(slug) {
      await commands.deleteGlobalSkill(slug);
    },
  };
}
