/** Documents that agents may be reminded of. */
export type DocumentSources = {
  /** Folders and files that were chosen, with how many documents each has now. */
  sources: { path: string; documents: number }[];
  /** Folders and files that are often good and nobody chose. */
  suggestions: string[];
};
