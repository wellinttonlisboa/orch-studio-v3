import { useMemo } from "react";
import { useTranslation } from "react-i18next";
import {
  OrchEntityPicker,
  type OrchEntityPickerItem,
} from "@/presentation/components/orch/OrchEntityPicker";

type GitBranchPickerProps = {
  branchNames: string[];
  value: string | null;
  onValueChange: (branch: string | null) => void;
  placeholderKey?: string;
  searchPlaceholderKey?: string;
  emptyLabelKey?: string;
  className?: string;
  disabled?: boolean;
  "data-testid"?: string;
};

export function GitBranchPicker({
  branchNames,
  value,
  onValueChange,
  placeholderKey = "projects.gitPicker.placeholder",
  searchPlaceholderKey = "projects.gitPicker.search",
  emptyLabelKey = "projects.gitPicker.empty",
  className,
  disabled,
  "data-testid": dataTestId,
}: GitBranchPickerProps) {
  const { t } = useTranslation();

  const items: OrchEntityPickerItem[] = useMemo(() => {
    const unique = [...new Set(branchNames.filter((name) => name.trim().length > 0))];
    unique.sort((left, right) => left.localeCompare(right));
    return unique.map((name) => ({ id: name, label: name }));
  }, [branchNames]);

  return (
    <OrchEntityPicker
      mode="single"
      items={items}
      value={value}
      onValueChange={onValueChange}
      placeholder={t(placeholderKey)}
      searchPlaceholder={t(searchPlaceholderKey)}
      emptyLabel={t(emptyLabelKey)}
      className={className}
      disabled={disabled || items.length === 0}
      data-testid={dataTestId}
    />
  );
}
