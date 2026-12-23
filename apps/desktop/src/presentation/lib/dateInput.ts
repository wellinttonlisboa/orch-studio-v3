/** Maps an HTML date input value to UTC midnight epoch ms. */
export function dateInputToUnixMs(value: string): number {
  return Date.parse(`${value}T00:00:00.000Z`);
}

/** Formats epoch ms for an HTML date input (UTC calendar day). */
export function unixMsToDateInput(ms: number): string {
  return new Date(ms).toISOString().slice(0, 10);
}
