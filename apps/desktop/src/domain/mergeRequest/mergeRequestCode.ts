import type { DiffLine } from "@/domain/agentRun/agentRun";

export interface HunkLine {
  kind: DiffLine["kind"];
  oldNumber: number | null;
  newNumber: number | null;
  text: string;
}

export interface FileDiff {
  path: string;
  previousPath: string | null;
  added: number;
  removed: number;
  /** Parts of the file that changed, in order. */
  hunks: HunkLine[][];
  /** Whether the server left the lines out, because they are too many. */
  leftOut: boolean;
}

export interface ReviewNote {
  author: string;
  text: string;
  writtenAtUnixMs: number;
}

/** A conversation of a review. */
export interface ReviewThread {
  id: string;
  /** Null for one about the whole merge request. */
  place: { path: string; oldLine: number | null; newLine: number | null } | null;
  /** Whether it still waits for something. */
  waits: boolean;
  resolved: boolean;
  notes: ReviewNote[];
}

export interface MergeRequestCode {
  files: FileDiff[];
  commits: { shortId: string; title: string; author: string }[];
  threads: ReviewThread[];
  /** What happened, in the words of the server. */
  activity: { author: string; text: string; atUnixMs: number }[];
  /** Whether there is more than what was read. */
  cut: boolean;
}
