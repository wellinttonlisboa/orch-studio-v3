/** ADR lifecycle status. */
export type AdrStatus = "proposed" | "accepted" | "deprecated" | "superseded";

export const adrStatuses: AdrStatus[] = ["proposed", "accepted", "deprecated", "superseded"];

export function parseAdrStatus(raw: string): AdrStatus | null {
  if ((adrStatuses as string[]).includes(raw)) {
    return raw as AdrStatus;
  }
  return null;
}
