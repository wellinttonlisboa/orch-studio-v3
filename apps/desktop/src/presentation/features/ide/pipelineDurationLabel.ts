/** Pipeline duration in the language of the person: 12m, 1h 18m. */
export function pipelineDurationLabel(durationMs: number, locale: string): string {
  const totalMinutes = Math.max(0, Math.round(durationMs / 60_000));
  const hours = Math.floor(totalMinutes / 60);
  const minutes = totalMinutes % 60;
  const hour = new Intl.NumberFormat(locale, {
    style: "unit",
    unit: "hour",
    unitDisplay: "narrow",
  });
  const minute = new Intl.NumberFormat(locale, {
    style: "unit",
    unit: "minute",
    unitDisplay: "narrow",
  });
  if (hours === 0) {
    return minute.format(minutes);
  }
  if (minutes === 0) {
    return hour.format(hours);
  }
  return `${hour.format(hours)} ${minute.format(minutes)}`;
}
