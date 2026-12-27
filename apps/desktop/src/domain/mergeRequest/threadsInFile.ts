import type { FileDiff, HunkLine, ReviewThread } from "@/domain/mergeRequest/mergeRequestCode";

/** Lines in a row, and the conversations about the last one. */
export type CodePart = { lines: HunkLine[]; threads: ReviewThread[] };

export type FileWithThreads = {
  hunks: CodePart[][];
  /** About lines that the change does not have anymore. */
  outside: ReviewThread[];
};

function isAbout(line: HunkLine, { place }: ReviewThread): boolean {
  if (place === null) {
    return false;
  }
  return place.newLine === null
    ? place.oldLine !== null && line.oldNumber === place.oldLine
    : line.newNumber === place.newLine;
}

/** Puts each conversation under the line that it is about. */
export function threadsInFile(file: FileDiff, threads: ReviewThread[]): FileWithThreads {
  let waiting = threads.filter((own) => own.place?.path === file.path);
  const hunks = file.hunks.map((lines) => {
    const parts: CodePart[] = [];
    let row: HunkLine[] = [];
    for (const line of lines) {
      row.push(line);
      const about = waiting.filter((own) => isAbout(line, own));
      if (about.length > 0) {
        parts.push({ lines: row, threads: about });
        row = [];
        waiting = waiting.filter((own) => !about.includes(own));
      }
    }
    return row.length > 0 ? [...parts, { lines: row, threads: [] }] : parts;
  });
  return { hunks, outside: waiting };
}
