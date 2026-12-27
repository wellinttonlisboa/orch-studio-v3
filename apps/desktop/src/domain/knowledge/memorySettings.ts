/** Whether agents are reminded of what is known about the project. */
export type MemorySettings = {
  /** What this level chose. Null follows the next one. */
  own: boolean | null;
  remembers: boolean;
};
