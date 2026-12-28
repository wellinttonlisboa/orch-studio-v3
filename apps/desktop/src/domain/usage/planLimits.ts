const WEEK_MINUTES = 7 * 24 * 60;
/** From here on a limit asks for attention. */
const NEAR_THE_END = 80;
/** With less than this used, the pace says nothing yet. */
const ENOUGH_TO_TELL = 10;

export type LimitWindowKind =
  | "session"
  | "week"
  | "week_of_model"
  | "month"
  | "cycle"
  | "cycle_of_own_models"
  | "cycle_of_other_models"
  | "other";

/** How much of a limit was used, as the CLI tells. */
export interface LimitWindow {
  kind: LimitWindowKind;
  /** Only of the week of a model. */
  model: string | null;
  /** From 0 to 100. */
  usedPercent: number;
  resetsAtUnixMs: number | null;
  lengthMinutes: number | null;
}

export type PlanLimitsState = "known" | "pays_by_use" | "signed_out" | "not_told" | "failed";

/** Limits of the plan that a CLI works with, for the whole computer. */
export interface PlanLimits {
  provider: string;
  plan: string | null;
  state: PlanLimitsState;
  windows: LimitWindow[];
  checkedAtUnixMs: number;
}

export interface LimitPace {
  /** Where the use would be if it were the same all the time, from 0 to 100. */
  expectedPercent: number;
  /** When it ends at this pace. None when it lasts until the window is whole again. */
  endsAtUnixMs: number | null;
}

/** Compares the use of a window with its time. None when the window does not tell its time. */
export function paceOf(window: LimitWindow, nowUnixMs: number): LimitPace | null {
  const { resetsAtUnixMs, lengthMinutes, usedPercent } = window;
  if (resetsAtUnixMs === null || !lengthMinutes || resetsAtUnixMs <= nowUnixMs) {
    return null;
  }
  const length = lengthMinutes * 60_000;
  const passed = Math.max(0, length - (resetsAtUnixMs - nowUnixMs));
  const endsAt = nowUnixMs + (passed / usedPercent) * (100 - usedPercent);
  const ends = usedPercent >= ENOUGH_TO_TELL && usedPercent < 100 && endsAt < resetsAtUnixMs;
  return { expectedPercent: (passed / length) * 100, endsAtUnixMs: ends ? endsAt : null };
}

/** The week that is nearest to its end, of the plan or of one of its models. */
export function weekOf({ windows }: PlanLimits): LimitWindow | null {
  const weeks = windows.filter((own) => own.lengthMinutes === WEEK_MINUTES);
  return weeks.reduce<LimitWindow | null>(
    (most, own) => (most && most.usedPercent >= own.usedPercent ? most : own),
    null,
  );
}

/** Whether a window is ending, or ends before it is whole again. */
export function needsAttention(window: LimitWindow, nowUnixMs: number): boolean {
  return isNearTheEnd(window) || Boolean(paceOf(window, nowUnixMs)?.endsAtUnixMs);
}

export function isNearTheEnd({ usedPercent }: LimitWindow): boolean {
  return usedPercent >= NEAR_THE_END;
}
