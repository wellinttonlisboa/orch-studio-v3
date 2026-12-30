/** One rendered lockfile line in the sync preview. */
export type LockfileDiffLine = {
  key: string;
  text: string;
  tone: "same" | "removed" | "added";
  number: number | null;
};

/** Line diff of the current lockfile against the proposed one. */
export function lockfileDiff(current: string, proposed: string): LockfileDiffLine[] {
  const before = current.split("\n");
  const after = proposed.split("\n");
  const lines: LockfileDiffLine[] = [];
  const seen = new Map<string, number>();
  let displayNumber = 1;
  const push = (text: string, tone: LockfileDiffLine["tone"]) => {
    const base = `${tone}:${text}`;
    const count = (seen.get(base) ?? 0) + 1;
    seen.set(base, count);
    lines.push({ key: `${base}:${count}`, text, tone, number: displayNumber });
    displayNumber += 1;
  };

  let i = 0;
  let j = 0;
  while (i < before.length || j < after.length) {
    const left = before[i];
    const right = after[j];
    if (left !== undefined && right !== undefined && left === right) {
      push(left, "same");
      i += 1;
      j += 1;
      continue;
    }
    if (left !== undefined && (right === undefined || !after.slice(j).includes(left))) {
      push(left, "removed");
      i += 1;
      continue;
    }
    if (right !== undefined) {
      push(right, "added");
      j += 1;
      continue;
    }
    break;
  }
  return lines;
}
