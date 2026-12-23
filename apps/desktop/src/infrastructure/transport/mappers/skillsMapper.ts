import type { Skill } from "@/domain/skills/skill";
import type { SkillDto } from "@/infrastructure/generated/bindings";

export function mapSkill(dto: SkillDto): Skill {
  return {
    slug: dto.slug,
    name: dto.name,
    description: dto.description,
    bodyMarkdown: dto.body_markdown,
    tags: dto.tags,
    updatedAtUnixMs: dto.updated_at_unix_ms ?? 0,
  };
}

export function toSkillDto(skill: Skill): SkillDto {
  return {
    slug: skill.slug,
    name: skill.name,
    description: skill.description,
    body_markdown: skill.bodyMarkdown,
    tags: skill.tags,
    updated_at_unix_ms: skill.updatedAtUnixMs,
  };
}
