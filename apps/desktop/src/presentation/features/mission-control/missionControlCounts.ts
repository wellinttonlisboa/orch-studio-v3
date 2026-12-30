/** All is the work that runs, waits, is queued, or finished today, in every project. */
export function missionControlAllCount(counts: {
  running: number;
  needs: number;
  queued: number;
  finished: number;
}): number {
  return counts.running + counts.needs + counts.queued + counts.finished;
}
