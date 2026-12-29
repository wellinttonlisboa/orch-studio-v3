/** Whose folder a skill is in. The app only writes in its own. */
export type SkillOrigin = "code_studio" | "claude_code" | "agents" | "codex";

/** Skill document. */
export interface Skill {
  slug: string;
  name: string;
  description: string;
  bodyMarkdown: string;
  tags: string[];
  updatedAtUnixMs: number;
  origin: SkillOrigin;
  /** Whether it is of this computer, and not of the project. */
  ofComputer: boolean;
}
