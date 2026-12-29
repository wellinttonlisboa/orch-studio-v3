import { useMemo } from "react";
import { useTranslation } from "react-i18next";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;
const LOG_1024 = Math.log(1024);

/** Numbers, money, and times in the language of the person. */
export function useFormats() {
  const { t, i18n } = useTranslation();
  const language = i18n.language;
  return useMemo(() => {
    const number = new Intl.NumberFormat(language);
    const money = new Intl.NumberFormat(language, { style: "currency", currency: "USD" });
    const time = new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit" });
    const dateTime = new Intl.DateTimeFormat(language, { dateStyle: "short", timeStyle: "short" });
    const compact = new Intl.NumberFormat(language, {
      notation: "compact",
      maximumFractionDigits: 1,
    });
    const percent = new Intl.NumberFormat(language, { style: "percent" });
    const day = new Intl.DateTimeFormat(language, { day: "2-digit", month: "2-digit" });
    const date = new Intl.DateTimeFormat(language, { dateStyle: "medium" });
    const wholeDay = new Intl.DateTimeFormat(language, {
      weekday: "long",
      day: "numeric",
      month: "long",
    });
    const weekday = new Intl.DateTimeFormat(language, {
      weekday: "long",
      hour: "2-digit",
      minute: "2-digit",
    });
    const relative = new Intl.RelativeTimeFormat(language, { numeric: "auto" });
    const size = (unit: string) =>
      new Intl.NumberFormat(language, { style: "unit", unit, maximumFractionDigits: 1 });
    const sizes = [size("byte"), size("kilobyte"), size("megabyte"), size("gigabyte")] as const;
    return {
      /** Size of a file. */
      size: (bytes: number) => {
        const step = Math.min(3, Math.max(0, Math.floor(Math.log(Math.max(1, bytes)) / LOG_1024)));
        return (sizes[step] ?? sizes[0]).format(bytes / 1024 ** step);
      },
      number: (value: number) => number.format(value),
      /** With one decimal, and the name of the size: 41.2M. */
      compact: (value: number) => compact.format(value),
      /** From 0 to 1. */
      percent: (value: number) => percent.format(value),
      day: (unixMs: number) => day.format(unixMs),
      /** A day with the name of the week and of the month. */
      wholeDay: (unixMs: number) => wholeDay.format(unixMs),
      /** A day with its year. */
      date: (unixMs: number) => date.format(unixMs),
      /** A day written as `YYYY-MM-DD`, that is the same in every time zone. */
      isoDay: (own: string) => date.format(new Date(`${own}T12:00:00`)),
      /** Of the next days, the name is enough. */
      soon: (unixMs: number) => {
        if (new Date(unixMs).toDateString() === new Date().toDateString()) {
          return t("time.today", { time: time.format(unixMs) });
        }
        return (unixMs - Date.now() < 6 * 24 * HOUR ? weekday : dateTime).format(unixMs);
      },
      /** Compact age of a waiting item: 3m ago. */
      shortAgo: (unixMs: number) => {
        const minutes = Math.max(0, Math.round((Date.now() - unixMs) / MINUTE));
        if (minutes < 60) {
          return t("time.shortMinutes", { count: minutes });
        }
        const hours = Math.round(minutes / 60);
        return hours < 24
          ? t("time.shortHours", { count: hours })
          : t("time.shortDays", { count: Math.round(hours / 24) });
      },
      /** How long ago, in its largest unit. */
      ago: (unixMs: number) => {
        const minutes = Math.max(0, Math.round((Date.now() - unixMs) / MINUTE));
        const hours = Math.round(minutes / 60);
        if (minutes < 60) {
          return relative.format(-minutes, "minute");
        }
        return hours < 24
          ? relative.format(-hours, "hour")
          : relative.format(-Math.round(hours / 24), "day");
      },
      time: (unixMs: number) => time.format(unixMs),
      /** Hour, minute, and second, as a live log writes it. */
      clock: (unixMs: number) =>
        new Intl.DateTimeFormat(language, {
          hour: "2-digit",
          minute: "2-digit",
          second: "2-digit",
          hour12: false,
        }).format(unixMs),
      usd: (value: number) => money.format(value),
      /** Tokens as the Overview writes them: 142k. */
      shortCount: (value: number) => {
        if (value >= 1_000_000) {
          const millions = value / 1_000_000;
          const text = Number.isInteger(millions)
            ? String(millions)
            : millions.toFixed(1).replace(/\.0$/, "");
          return `${text}M`;
        }
        if (value >= 1_000) {
          const thousands = value / 1_000;
          const text = Number.isInteger(thousands)
            ? String(thousands)
            : thousands.toFixed(1).replace(/\.0$/, "");
          return `${text}k`;
        }
        return number.format(value);
      },
      /** Weekday and time of a reset, as `Wed 03:00`. */
      shortReset: (unixMs: number) => {
        const weekday = new Intl.DateTimeFormat(language, { weekday: "short" }).format(unixMs);
        const clock = new Intl.DateTimeFormat(language, {
          hour: "2-digit",
          minute: "2-digit",
          hour12: false,
        }).format(unixMs);
        return `${weekday} ${clock}`;
      },
      /** Compact elapsed time of a run: 6m 05s. */
      elapsed: (ms: number) => {
        const whole = Math.max(0, Math.round(ms / 1_000));
        if (whole < 60) {
          return t("time.elapsedSeconds", { seconds: whole });
        }
        const minutes = Math.floor(whole / 60);
        const seconds = String(whole % 60).padStart(2, "0");
        return t("time.elapsed", { minutes, seconds });
      },
      /** Day and time; today is only named. */
      dateTime: (unixMs: number) =>
        new Date(unixMs).toDateString() === new Date().toDateString()
          ? t("time.today", { time: time.format(unixMs) })
          : dateTime.format(unixMs),
      /** How long something took, in its two largest units. */
      duration: (ms: number) => {
        const whole = Math.max(0, Math.round(ms / 1_000)) * 1_000;
        if (whole < MINUTE) {
          return t("time.seconds", { seconds: whole / 1_000 });
        }
        if (whole < HOUR) {
          const minutes = Math.floor(whole / MINUTE);
          return t("time.minutes", { minutes, seconds: (whole % MINUTE) / 1_000 });
        }
        const hours = Math.floor(whole / HOUR);
        return t("time.hours", { hours, minutes: Math.floor((whole % HOUR) / MINUTE) });
      },
    };
  }, [language, t]);
}
