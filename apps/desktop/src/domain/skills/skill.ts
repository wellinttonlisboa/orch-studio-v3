/** Project skill document. */
export interface Skill {
  slug: string;
  name: string;
  description: string;
  bodyMarkdown: string;
  tags: string[];
  updatedAtUnixMs: number;
}
