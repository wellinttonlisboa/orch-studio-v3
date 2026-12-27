/** How much of the memory of the model is taken. */
export interface ContextWindow {
  /** When the run first told. */
  beganTokens: number;
  usedTokens: number;
  /** Null when the CLI does not tell. */
  sizeTokens: number | null;
}

/** From here on the agent soon has to sum the conversation up. */
const NEARLY_FULL = 0.8;

/** From 0 to 1. Null when the size is not known. */
export function contextFilled({ usedTokens, sizeTokens }: ContextWindow): number | null {
  return sizeTokens ? Math.min(1, usedTokens / sizeTokens) : null;
}

export function isNearlyFull(context: ContextWindow): boolean {
  return (contextFilled(context) ?? 0) >= NEARLY_FULL;
}

/** One run of a conversation, as far as the memory of the model goes. */
export type ContextReading = {
  runId: string;
  model: string | null;
  context: ContextWindow | null;
};

/**
 * The memory as it is now, from the oldest run to the newest. Some CLIs only tell its size at the
 * end: until then it is the one of an earlier run with the same model.
 */
export function currentContext(runs: ContextReading[]): ContextWindow | null {
  const last = runs.findLast((own) => own.context !== null);
  if (!last?.context || last.context.sizeTokens !== null) {
    return last?.context ?? null;
  }
  const before = runs.findLast(
    (own) => own.context?.sizeTokens && (last.model === null || own.model === last.model),
  );
  return { ...last.context, sizeTokens: before?.context?.sizeTokens ?? null };
}

/** What takes a part of the memory. */
export type ContextShare =
  /** What the CLI reads before the first message: rules, tools, and MCP servers. */
  | { kind: "start"; tokens: number }
  /** What the agent summed up. */
  | { kind: "summary"; tokens: number }
  | { kind: "message"; runId: string; tokens: number }
  | { kind: "others"; count: number; tokens: number };

/** What takes most of the memory, the largest first. The rest comes together at the end. */
export function contextShares(runs: ContextReading[], most: number): ContextShare[] {
  let shares: Exclude<ContextShare, { kind: "others" }>[] = [];
  let used = 0;
  for (const { runId, context } of runs) {
    if (!context) {
      continue;
    }
    if (used === 0) {
      shares.push({ kind: "start", tokens: context.beganTokens });
      used = context.beganTokens;
    }
    if (context.usedTokens < used) {
      shares = [{ kind: "summary", tokens: context.usedTokens }];
    } else {
      shares.push({ kind: "message", runId, tokens: context.usedTokens - used });
    }
    used = context.usedTokens;
  }
  const sorted = shares
    .filter((own) => own.tokens > 0)
    .sort((left, right) => right.tokens - left.tokens);
  if (sorted.length <= most) {
    return sorted;
  }
  const rest = sorted.slice(most - 1);
  const tokens = rest.reduce((sum, own) => sum + own.tokens, 0);
  return [...sorted.slice(0, most - 1), { kind: "others", count: rest.length, tokens }];
}
