/** Lines added and removed, or nothing when the CLI does not tell them. */
export function LineCounts({ added, removed }: { added: number | null; removed: number | null }) {
  if (added === null && removed === null) {
    return null;
  }
  return (
    <span className="shrink-0 font-mono text-xs tabular-nums">
      <span className="text-status-emerald">+{added ?? 0}</span>{" "}
      <span className="text-status-rose">−{removed ?? 0}</span>
    </span>
  );
}
