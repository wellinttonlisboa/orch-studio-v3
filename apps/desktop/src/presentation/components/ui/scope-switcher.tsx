import { useTranslation } from "react-i18next";
import type { FeatureScope } from "@/domain/scope/featureScope";
import { cn } from "@/presentation/lib/cn";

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
    <fieldset
      data-testid={testId}
      className="inline-flex rounded-md border border-border-hairline bg-surface-2 p-0.5"
      aria-label={t("scope.switcher.label")}
    >
      <ScopeOption
        active={scope === "project"}
        onClick={() => onScopeChange("project")}
        label={t("scope.project", { name: projectLabel })}
        testId={`${testId}-project`}
      />
      <ScopeOption
        active={scope === "global"}
        onClick={() => onScopeChange("global")}
        label={t("scope.global")}
        testId={`${testId}-global`}
      />
    </fieldset>
  );
}

function ScopeOption({
  active,
  onClick,
  label,
  testId,
}: {
  active: boolean;
  onClick: () => void;
  label: string;
  testId: string;
}) {
  return (
    <button
      type="button"
      data-testid={testId}
      className={cn(
        "rounded px-2.5 py-1 text-xs font-medium transition-colors duration-motion-fast",
        active
          ? "bg-accent-muted text-text-primary"
          : "text-text-secondary hover:text-text-primary",
      )}
      aria-pressed={active}
      onClick={onClick}
    >
      {label}
    </button>
  );
}
