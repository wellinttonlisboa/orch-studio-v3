import type { TransportKind } from "@/application/ports/systemGateway";
import type { Skill } from "@/domain/skills/skill";
import type { SkillCatalog } from "@/domain/skills/skillCatalog";

/** Port for project and global skills catalogs. */
export interface SkillsGateway {
  readonly kind: TransportKind;
  listSkills(projectId: string): Promise<SkillCatalog>;
  getSkill(projectId: string, slug: string): Promise<Skill>;
  saveSkill(projectId: string, skill: Skill): Promise<Skill>;
  deleteSkill(projectId: string, slug: string): Promise<void>;
  listGlobalSkills(): Promise<SkillCatalog>;
  getGlobalSkill(slug: string): Promise<Skill>;
  saveGlobalSkill(skill: Skill): Promise<Skill>;
  deleteGlobalSkill(slug: string): Promise<void>;
}
