/** Formats bootstrap failures for the splash error detail panel. */
export function formatBootstrapError(error: unknown): string {
  if (error instanceof Error) {
    return error.message;
  }
  return String(error);
}
