import type { Skill } from "@/domain/skills/skill";

/** A skill that was found and cannot be used. */
export interface UnreadableSkill {
  place: string;
  /** Code of the reason, whose message mentions the place. */
  code: string;
}

/** The skills of a place, and what a person has to correct there. */
export interface SkillCatalog {
  skills: Skill[];
  unreadable: UnreadableSkill[];
}
