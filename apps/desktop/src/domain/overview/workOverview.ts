import type { AgentRunSummary } from "@/domain/agentRun/agentRun";
import { sumOf, type UsageBucket } from "@/domain/usage/usageReport";

const WEEK_MS = 7 * 24 * 60 * 60_000;

/** A run that ended, with the name of what it was for. */
export interface EndedWork extends AgentRunSummary {
  projectId: string;
  /** Null when it works for a card. */
  conversationId: string | null;
  /** Name of the card or of the conversation, or empty. */
  title: string;
}

/** The runs that ended today, in every project. */
export interface EndedToday {
  total: number;
  /** The last ones, newest first, as many as were asked for. */
  runs: EndedWork[];
}

/** What was done in every project, and what agents learned. */
export interface WorkOverview {
  /** How the person is called, when something on this computer tells it. */
  personName: string | null;
  completedToday: number;
  failedToday: number;
  /** When each delivered card went to production. */
  deliveredAtUnixMs: number[];
  /** Only the projects where something waits for the person. */
  proposals: { projectId: string; count: number }[];
}

/** A number of the last seven days, and the same of the seven before. */
export interface WeekByWeek {
  now: number;
  before: number;
}

export function deliveriesByWeek(deliveredAtUnixMs: number[], nowUnixMs: number): WeekByWeek {
  const since = (from: number, until: number) =>
    deliveredAtUnixMs.filter((at) => at > from && at <= until).length;
  const week = nowUnixMs - WEEK_MS;
  return { now: since(week, nowUnixMs), before: since(week - WEEK_MS, week) };
}

/** Takes a day in each bucket. */
export function costByWeek(days: UsageBucket[]): WeekByWeek {
  const cost = (own: UsageBucket[]) => sumOf(own.flatMap((day) => day.providers)).costUsd;
  return { now: cost(days.slice(-7)), before: cost(days.slice(-14, -7)) };
}
