import { useMemo } from "react";
import { useTranslation } from "react-i18next";

const MINUTE = 60_000;
const HOUR = 60 * MINUTE;

/** Numbers, money, and times in the language of the person. */
export function useFormats() {
  const { t, i18n } = useTranslation();
  const language = i18n.language;
  return useMemo(() => {
    const number = new Intl.NumberFormat(language);
    const money = new Intl.NumberFormat(language, { style: "currency", currency: "USD" });
    const time = new Intl.DateTimeFormat(language, { hour: "2-digit", minute: "2-digit" });
    const dateTime = new Intl.DateTimeFormat(language, { dateStyle: "short", timeStyle: "short" });
    return {
      number: (value: number) => number.format(value),
      time: (unixMs: number) => time.format(unixMs),
      usd: (value: number) => money.format(value),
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
