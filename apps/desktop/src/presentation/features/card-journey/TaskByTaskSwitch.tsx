import { useId } from "react";
import { useTranslation } from "react-i18next";
import { Switch } from "@/presentation/components/ui/switch";

type TaskByTaskSwitchProps = {
  checked: boolean;
  onChange: (checked: boolean) => void;
};

/** Gives each task of the implementation a run of its own. */
export function TaskByTaskSwitch({ checked, onChange }: TaskByTaskSwitchProps) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <div className="mt-3 border-t border-border-hairline pt-3">
      <div className="flex items-center justify-between gap-3">
        <label htmlFor={id} className="text-xs text-text-primary">
          {t("cardJourney.eachTask.title")}
        </label>
        <Switch
          id={id}
          checked={checked}
          onCheckedChange={onChange}
          aria-describedby={`${id}-text`}
          data-testid="run-each-task"
        />
      </div>
      <p id={`${id}-text`} className="mt-1 text-xs text-text-muted">
        {t("cardJourney.eachTask.text")}
      </p>
    </div>
  );
}
