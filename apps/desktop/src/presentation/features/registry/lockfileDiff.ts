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
  const push = (text: string, tone: LockfileDiffLine["tone"], number: number | null) => {
    if (text === "" && tone === "same") {
      return;
    }
    const base = `${tone}:${text}`;
    const count = (seen.get(base) ?? 0) + 1;
    seen.set(base, count);
    lines.push({ key: `${base}:${count}`, text, tone, number });
  };

  let i = 0;
  let j = 0;
  let proposedNumber = 1;
  while (i < before.length || j < after.length) {
    const left = before[i];
    const right = after[j];
    if (left !== undefined && right !== undefined && left === right) {
      push(left, "same", left === "" ? null : proposedNumber);
      if (left !== "") proposedNumber += 1;
      i += 1;
      j += 1;
      continue;
    }
    if (left !== undefined && (right === undefined || !after.slice(j).includes(left))) {
      push(left, "removed", null);
      i += 1;
      continue;
    }
    if (right !== undefined) {
      push(right, "added", right === "" ? null : proposedNumber);
      if (right !== "") proposedNumber += 1;
      j += 1;
      continue;
    }
    break;
  }
  return lines;
}
