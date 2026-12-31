import type { DiffLine, FileChange } from "@/domain/agentRun/agentRun";

function oldNumber(line: DiffLine): number | null {
  return line.kind === "added" ? null : line.number;
}

function newNumber(line: DiffLine): number | null {
  return line.kind === "removed" ? null : line.number;
}

function firstNumber(lines: DiffLine[], side: "old" | "new"): number {
  for (const line of lines) {
    const number = side === "old" ? oldNumber(line) : newNumber(line);
    if (number !== null) {
      return number;
    }
  }
  return 1;
}

/** Enclosing symbol named after the hunk header, when a context line tells it. */
export function hunkSymbol(lines: DiffLine[]): string {
  const context = lines.find((line) => line.kind === "context" && line.text.trim().length > 0);
  return context ? context.text.trim() : "";
}

/** Unified patch of one file change, keeping the line numbers the CLI told. */
export function fileChangePatch(file: FileChange): string {
  if (file.lines.length === 0) {
    return "";
  }
  const oldCount = file.lines.filter((line) => line.kind !== "added").length;
  const newCount = file.lines.filter((line) => line.kind !== "removed").length;
  const symbol = hunkSymbol(file.lines);
  const body = file.lines.map((line) => {
    const mark = line.kind === "added" ? "+" : line.kind === "removed" ? "-" : " ";
    return `${mark}${line.text}`;
  });
  return [
    `--- a/${file.path}`,
    `+++ b/${file.path}`,
    `@@ -${firstNumber(file.lines, "old")},${oldCount} +${firstNumber(file.lines, "new")},${newCount} @@${symbol ? ` ${symbol}` : ""}`,
    ...body,
    "",
  ].join("\n");
}

/** Hunk headers of a unified patch. */
export function patchHunks(patch: string): string[] {
  return patch.split("\n").filter((line) => line.startsWith("@@"));
}
