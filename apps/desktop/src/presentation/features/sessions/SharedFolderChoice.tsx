import { Folder, GitBranch, type LucideIcon } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import type { WorkingAgent } from "@/domain/agentRun/workingAgent";
import { Badge } from "@/presentation/components/ui/badge";
import { SharedFolderNotice } from "@/presentation/features/sessions/SharedFolderNotice";
import { cn } from "@/presentation/lib/cn";

type SharedFolderChoiceProps = {
  agent: WorkingAgent;
  separateCopy: boolean;
  onChange: (separateCopy: boolean) => void;
};

/** Another agent already works in the project: this one may have a copy of its own. */
export function SharedFolderChoice({ agent, separateCopy, onChange }: SharedFolderChoiceProps) {
  const { t } = useTranslation();
  return (
    <div className="space-y-2" data-testid="sessions-shared-folder">
      <SharedFolderNotice agent={agent} />
      <fieldset className="space-y-2">
        <legend className="sr-only">{t("sessions.shared.legend")}</legend>
        <Option
          icon={GitBranch}
          title={t("sessions.shared.copy")}
          text={t("sessions.shared.copyText")}
          suggested
          checked={separateCopy}
          onPick={() => onChange(true)}
        />
        <Option
          icon={Folder}
          title={t("sessions.shared.same")}
          text={t("sessions.shared.sameText")}
          checked={!separateCopy}
          onPick={() => onChange(false)}
        />
      </fieldset>
    </div>
  );
}

type OptionProps = {
  icon: LucideIcon;
  title: string;
  text: string;
  suggested?: boolean;
  checked: boolean;
  onPick: () => void;
};

function Option({ icon: Icon, title, text, suggested, checked, onPick }: OptionProps) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <label
      htmlFor={id}
      className={cn(
        "flex cursor-pointer items-start gap-3 rounded-xl border px-4 py-3",
        checked
          ? "border-accent-brand bg-accent-brand/8"
          : "border-border-subtle bg-surface-elevated hover:border-accent-brand/60",
      )}
    >
      <input
        id={id}
        type="radio"
        name="shared-folder"
        className="mt-1 accent-accent-brand"
        aria-describedby={`${id}-text`}
        checked={checked}
        onChange={onPick}
      />
      <Icon className="mt-0.5 size-4 shrink-0 text-accent-brand-bright" aria-hidden />
      <span className="min-w-0">
        <span className="flex items-center gap-2 text-sm font-semibold">
          {title}
          {suggested ? <Badge variant="info">{t("sessions.shared.suggested")}</Badge> : null}
        </span>
        <span id={`${id}-text`} className="block text-[13px] text-text-secondary">
          {text}
        </span>
      </span>
    </label>
  );
}
