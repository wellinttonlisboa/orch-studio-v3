import { useTranslation } from "react-i18next";
import type { FeatureScope } from "@/domain/scope/featureScope";
import { Segmented } from "@/presentation/components/ui/segmented";

type ScopeSwitcherProps = {
  scope: FeatureScope;
  onScopeChange: (scope: FeatureScope) => void;
  projectLabel: string;
  "data-testid"?: string;
};

export function ScopeSwitcher({
  scope,
  onScopeChange,
  projectLabel,
  "data-testid": testId = "feature-scope-switcher",
}: ScopeSwitcherProps) {
  const { t } = useTranslation();
  return (
    <Segmented
      label={t("scope.switcher.label")}
      options={[
        { value: "project", label: t("scope.project", { name: projectLabel }) },
        { value: "global", label: t("scope.global") },
      ]}
      value={scope}
      onChange={onScopeChange}
      data-testid={testId}
    />
  );
}
