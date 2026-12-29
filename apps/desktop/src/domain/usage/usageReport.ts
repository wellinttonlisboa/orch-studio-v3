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

/** Consumption of a CLI, whether or not it is counted in the report. */
export interface ProviderUsage extends NamedUsage {
  /** In the period. */
  lastUsedAtUnixMs: number;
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

/** What tokens were for. The cost that came as one number has no kind. */
export type UsageKindName = "input" | "cached" | "written" | "output" | "untold";

export interface UsageKind {
  kind: UsageKindName;
  tokens: number;
  costUsd: number;
}

/** The account of a CLI that keeps no tokens on this computer. */
export interface AccountReading {
  provider: string;
  state: "read" | "signed_out" | "failed";
  /** Until when everything is known. */
  readAtUnixMs: number | null;
}

export type CliHistoryPermission = "not_asked" | "allowed" | "refused";

/** What was read of the work of the CLIs, on this computer and in their accounts. */
export interface CliHistory {
  permission: CliHistoryPermission;
  reading: boolean;
  sessions: number;
  readAtUnixMs: number | null;
  accounts: AccountReading[];
}

/** What was consumed in a period. Each list has the largest cost first. */
export interface UsageReport {
  total: UsageAmount;
  kinds: UsageKind[];
  /** Every CLI with something in the period, also the ones that were left out. */
  providers: ProviderUsage[];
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
export type UsagePeriod = (typeof USAGE_PERIODS)[number] | "today";

/** What the screen shows. */
export type UsageView = UsageMetric | "limits";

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

/** What each CLI consumed, the largest first. */
export function byProvider(buckets: UsageBucket[], metric: UsageMetric): NamedUsage[] {
  const rows = new Map<string, NamedUsage[]>();
  for (const own of buckets.flatMap((bucket) => bucket.providers)) {
    rows.set(own.id, [...(rows.get(own.id) ?? []), own]);
  }
  return [...rows]
    .map(([id, own]) => ({ id, amount: sumOf(own) }))
    .sort((left, right) => measureOf(right.amount, metric) - measureOf(left.amount, metric));
}

/** Accounts whose last days are not in the numbers. */
export function lateAccounts({ permission, accounts }: CliHistory): AccountReading[] {
  return permission === "allowed" ? accounts.filter((own) => own.state !== "read") : [];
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
