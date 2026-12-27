/** Tokens, and an estimate of what they cost in the API. */
export interface UsageAmount {
  inputTokens: number;
  cachedTokens: number;
  outputTokens: number;
  costUsd: number;
  /** What the cache spared. */
  savedUsd: number;
}

/** Consumption of one CLI, card, conversation, or stage. */
export interface NamedUsage {
  id: string;
  amount: UsageAmount;
}

/** A day or an hour of the period. */
export interface UsageBucket {
  startsAtUnixMs: number;
  providers: NamedUsage[];
}

export interface ModelUsage {
  provider: string;
  model: string | null;
  amount: UsageAmount;
}

export interface ProjectUsage {
  /** None for the folders of no project. */
  projectId: string | null;
  name: string | null;
  amount: UsageAmount;
  /** The part of the cost that was not made by this app. */
  outsideUsd: number;
}

/** Something that is missing from the numbers. */
export type UsageGap =
  | { kind: "silent_runs"; provider: string; runs: number }
  | { kind: "unknown_price"; model: string; tokens: number };

export type CliHistoryPermission = "not_asked" | "allowed" | "refused";

/** What was read of the sessions that the CLIs keep on this computer. */
export interface CliHistory {
  permission: CliHistoryPermission;
  reading: boolean;
  sessions: number;
  readAtUnixMs: number | null;
}

/** What was consumed in a period. Each list has the largest cost first. */
export interface UsageReport {
  total: UsageAmount;
  buckets: UsageBucket[];
  cards: NamedUsage[];
  conversations: NamedUsage[];
  stages: NamedUsage[];
  models: ModelUsage[];
  projects: ProjectUsage[];
  gaps: UsageGap[];
  /** Day of the prices, as `YYYY-MM-DD`. */
  pricesTakenOn: string;
  history: CliHistory;
}

export const USAGE_PERIODS = ["24h", "7d", "30d", "90d"] as const;
export type UsagePeriod = (typeof USAGE_PERIODS)[number];

/** What a chart or a bar compares. */
export type UsageMetric = "cost" | "tokens";

export function tokensOf(amount: UsageAmount): number {
  return amount.inputTokens + amount.cachedTokens + amount.outputTokens;
}

export function measureOf(amount: UsageAmount, metric: UsageMetric): number {
  return metric === "cost" ? amount.costUsd : tokensOf(amount);
}

/** Part of what the models read that came from the cache, from 0 to 1. */
export function cachedShare({ inputTokens, cachedTokens }: UsageAmount): number {
  const read = inputTokens + cachedTokens;
  return read > 0 ? cachedTokens / read : 0;
}

/** Whether anything was consumed, or should have been told. */
export function hasUsage({ total, gaps }: UsageReport): boolean {
  return tokensOf(total) > 0 || total.costUsd > 0 || gaps.length > 0;
}

export function sumOf(rows: NamedUsage[]): UsageAmount {
  const sum = { inputTokens: 0, cachedTokens: 0, outputTokens: 0, costUsd: 0, savedUsd: 0 };
  for (const { amount } of rows) {
    sum.inputTokens += amount.inputTokens;
    sum.cachedTokens += amount.cachedTokens;
    sum.outputTokens += amount.outputTokens;
    sum.costUsd += amount.costUsd;
    sum.savedUsd += amount.savedUsd;
  }
  return sum;
}
