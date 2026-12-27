import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import { scheduleWords } from "@/domain/automations/scheduleWords";

/** A Sunday, to name the days of the week from. */
const SUNDAY = Date.UTC(2023, 0, 1);
const DAY = 86_400_000;

/** Says a schedule in words. Null when it is better read as it was written. */
export function useScheduleLabel() {
  const { t, i18n } = useTranslation();
  const language = i18n.language;
  return useCallback(
    (schedule: string): string | null => {
      const words = scheduleWords(schedule);
      if (!words) return null;
      if (words.kind === "every") {
        return t(`automations.schedule.every.${words.unit}`, { count: words.count });
      }
      const clock = new Intl.DateTimeFormat(language, { timeStyle: "short" });
      const time = clock.format(new Date(2023, 0, 1, words.hour, words.minute));
      if (words.kind === "weekly") {
        const name = new Intl.DateTimeFormat(language, { weekday: "long", timeZone: "UTC" });
        const names = words.days.map((day) => name.format(SUNDAY + day * DAY));
        const days = new Intl.ListFormat(language).format(names);
        return t("automations.schedule.weekly", { days, time });
      }
      return words.kind === "monthly"
        ? t("automations.schedule.monthly", { day: words.day, time })
        : t(`automations.schedule.${words.kind}`, { time });
    },
    [language, t],
  );
}
