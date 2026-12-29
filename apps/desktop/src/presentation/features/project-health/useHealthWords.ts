import { useTranslation } from "react-i18next";

type Counts = { failCount: number; warnCount: number };

/** Says how many problems there are, and how many things could be better. */
export function useHealthWords(): (counts: Counts) => string {
  const { t } = useTranslation();
  return ({ failCount, warnCount }) => {
    const problems = t("health.problems", { count: failCount });
    const points = t("health.points", { count: warnCount });
    if (failCount > 0 && warnCount > 0) {
      return t("health.both", { problems, points });
    }
    if (failCount > 0) {
      return problems;
    }
    return warnCount > 0 ? points : t("health.fine.title");
  };
}
