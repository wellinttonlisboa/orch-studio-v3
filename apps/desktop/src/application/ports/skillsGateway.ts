import type { TransportKind } from "@/application/ports/systemGateway";
import type { Skill } from "@/domain/skills/skill";

/** Port for project and global skills catalogs. */
export interface SkillsGateway {
  readonly kind: TransportKind;
  listSkills(projectId: string): Promise<Skill[]>;
  getSkill(projectId: string, slug: string): Promise<Skill>;
  saveSkill(projectId: string, skill: Skill): Promise<Skill>;
  deleteSkill(projectId: string, slug: string): Promise<void>;
  listGlobalSkills(): Promise<Skill[]>;
  getGlobalSkill(slug: string): Promise<Skill>;
  saveGlobalSkill(skill: Skill): Promise<Skill>;
  deleteGlobalSkill(slug: string): Promise<void>;
}
