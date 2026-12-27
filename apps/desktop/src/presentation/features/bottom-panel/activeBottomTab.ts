import type { BottomTab } from "@/stores/workbenchStore";

/** The tab to show: the picked one, or the closest one that still exists. */
export function activeBottomTab(
  picked: BottomTab | null,
  terminalIds: string[],
  page: { ids: string[]; first: string } | null,
): BottomTab | null {
  const known = picked?.type === "terminal" ? terminalIds : (page?.ids ?? []);
  if (picked && known.includes(picked.id)) {
    return picked;
  }
  if (page && picked?.type !== "terminal") {
    return { type: "page", id: page.first };
  }
  const last = terminalIds.at(-1);
  if (last !== undefined) {
    return { type: "terminal", id: last };
  }
  return page ? { type: "page", id: page.first } : null;
}
