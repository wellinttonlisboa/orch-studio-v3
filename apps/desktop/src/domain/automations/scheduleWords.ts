/** A schedule that can be said in words. */
export type ScheduleWords =
  | { kind: "every"; count: number; unit: "second" | "minute" | "hour" | "day" }
  /** Days of the week from Sunday, which is 0. */
  | { kind: "weekly"; days: number[]; hour: number; minute: number }
  | { kind: "workdays"; hour: number; minute: number }
  | { kind: "daily"; hour: number; minute: number }
  | { kind: "monthly"; day: number; hour: number; minute: number };

const UNITS = { s: "second", m: "minute", h: "hour", d: "day" } as const;
const WEEKDAYS = ["SUN", "MON", "TUE", "WED", "THU", "FRI", "SAT"];
const WORKDAYS = "1,2,3,4,5";

/** Reads the common schedules. Null for the others, which are shown as they were written. */
export function scheduleWords(schedule: string): ScheduleWords | null {
  const every = /^@every\s+(\d+)([smhd])$/.exec(schedule.trim());
  if (every) {
    return {
      kind: "every",
      count: Number(every[1]),
      unit: UNITS[every[2] as keyof typeof UNITS],
    };
  }
  const fields = schedule.trim().split(/\s+/);
  const [minute = "", hour = "", day = "", month = "", weekday = ""] = fields;
  if (fields.length !== 5 || month !== "*") return null;
  const step = /^\*\/(\d+)$/;
  if (day === "*" && weekday === "*") {
    const minutes = Number(step.exec(minute)?.[1]);
    // A step that does not divide the hour begins again in each one.
    if (hour === "*" && minutes && 60 % minutes === 0) {
      return { kind: "every", count: minutes, unit: "minute" };
    }
  }
  if (!/^\d{1,2}$/.test(minute) || !/^\d{1,2}$/.test(hour)) return null;
  const at = { hour: Number(hour), minute: Number(minute) };
  if (at.hour > 23 || at.minute > 59) return null;
  if (weekday === "*") {
    if (day === "*") return { kind: "daily", ...at };
    const number = Number(day);
    return /^\d{1,2}$/.test(day) && number >= 1 && number <= 31
      ? { kind: "monthly", day: number, ...at }
      : null;
  }
  const days = day === "*" ? weekdaysOf(weekday) : null;
  if (!days) return null;
  return days.join() === WORKDAYS ? { kind: "workdays", ...at } : { kind: "weekly", days, ...at };
}

function weekdaysOf(field: string): number[] | null {
  const number = (text: string) => {
    const named = WEEKDAYS.indexOf(text.toUpperCase());
    if (named >= 0) return named;
    return /^[0-7]$/.test(text) ? Number(text) : Number.NaN;
  };
  const days = field.split(",").flatMap((part) => {
    const [first = "", last = first] = part.split("-");
    const [from, to] = [number(first), number(last)];
    if (Number.isNaN(from) || Number.isNaN(to) || from > to) return [Number.NaN];
    return Array.from({ length: to - from + 1 }, (_, at) => (from + at) % 7);
  });
  if (days.some(Number.isNaN)) return null;
  return [...new Set(days)].sort((a, b) => a - b);
}
