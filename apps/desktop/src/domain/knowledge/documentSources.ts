/** A folder or a file that was chosen. */
export type DocumentSource = {
  path: string;
  documents: number;
  /** How many of them nobody read yet. */
  waiting: number;
  /** The ones where nothing could be read. */
  unread: string[];
};

/** Documents that agents may be reminded of. */
export type DocumentSources = {
  sources: DocumentSource[];
  /** Folders and files that are often good and nobody chose. */
  suggestions: string[];
};
