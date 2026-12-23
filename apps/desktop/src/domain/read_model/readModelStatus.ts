/** SQLite workspace index statistics. */
export type ReadModelStatus = {
  schemaVersion: number;
  lastRebuiltUnixMs: number | null;
  projectCount: number;
  cardCount: number;
  sprintCount: number;
  knowledgeCount: number;
  skillCount: number;
};
