import type { TFunction } from "i18next";
import type { ActivityText } from "@/domain/journal/activityText";

/** Values that are tokens of the app, by the texts that name them. */
const TOKENS: Record<string, string> = {
  outcome: "cardJourney.verification.outcome",
  stage: "cardStage",
  timing: "cardJourney.verification.hookTiming",
};

/** What a line of the history says, in the language of the person. */
export function activityTextLabel(text: ActivityText, t: TFunction): string {
  if (text.kind === "written") {
    return text.text;
  }
  const values = Object.entries(text.values).map(([name, value]) => {
    const texts = TOKENS[name];
    return [name, texts ? t(`${texts}.${value}`, { defaultValue: value }) : value];
  });
  const key = text.code.startsWith("activity.") ? text.code : `errors.${text.code}`;
  return t(key, {
    ...(Object.fromEntries(values) as Record<string, string>),
    defaultValue: text.code,
  });
}
