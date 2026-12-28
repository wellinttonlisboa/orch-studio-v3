export const SUBJECT_READERS = ["cli", "computer", "openai", "voyage"] as const;

/** Who finds what is about the same subject. Without one, only the same words are found. */
export type SubjectReader = (typeof SUBJECT_READERS)[number] | "nobody";

/** Names of the services that get texts, and of their keys in the vault. */
export const SERVICES = {
  openai: { name: "OpenAI", keyName: "OPENAI_API_KEY" },
  voyage: { name: "Voyage", keyName: "VOYAGE_API_KEY" },
} as const;
export type SubjectService = keyof typeof SERVICES;

export function isService(reader: SubjectReader): reader is SubjectService {
  return reader in SERVICES;
}

export type LocalModel = {
  state: "missing" | "coming" | "ready" | "failed";
  doneBytes: number;
  bytes: number;
  /** Code of why it did not come. */
  failure: string | null;
};

/** How the reading of subjects goes. */
export type SubjectReading = {
  reader: SubjectReader;
  /** Parts of the project that were read, of how many. */
  read: number;
  parts: number;
  /** Code of what keeps it from going on. */
  trouble: string | null;
  model: LocalModel;
  /** The services that there is a key for. */
  keys: SubjectService[];
};

/** Whether something is on the way, and the screen has to look again. */
export function isGoingOn({ reader, read, parts, model }: SubjectReading): boolean {
  return model.state === "coming" || (reader !== "nobody" && read < parts);
}
