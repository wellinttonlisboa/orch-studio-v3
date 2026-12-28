import { useCallback } from "react";
import { useTranslation } from "react-i18next";
import type { ProjectPick } from "@/domain/project/projectFilter";

/** Names of what the projects are filtered by. A branch or a language is its own name. */
export function usePickLabel(): (pick: ProjectPick) => string {
  const { t } = useTranslation();
  return useCallback(
    ({ facet, value }) =>
      facet === "git" || facet === "opened" ? t(`projects.filter.${facet}.${value}`) : value,
    [t],
  );
}
