import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useFolderAnalysis } from "@/application/useCases/projects/useFolderAnalysis";
import { folderName } from "@/domain/project/folderName";
import { useErrorText } from "@/presentation/hooks/useErrorText";

/** A folder that becomes a project, the name it gets, and what is wrong with it. */
export function useFolderToAdd(refusal: unknown) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const [path, setPath] = useState("");
  const [written, setWritten] = useState<string | null>(null);
  const { analysis, error } = useFolderAnalysis(path);
  const missing = analysis !== null && !analysis.directoryExists;
  const problem = refusal ?? error;
  return {
    path,
    setPath,
    written,
    setWritten,
    usual: missing ? "" : folderName(path),
    /** Only of a folder that is there. */
    analysis: missing ? null : analysis,
    problem: missing ? t("projects.add.noFolder") : problem ? errorText(problem) : null,
    input: { path: path.trim(), displayName: written?.trim() || undefined },
  };
}
