import { Check, KeyRound } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveIssueKey } from "@/application/useCases/issue/useSaveIssueKey";
import { addressHost, type IssueSource } from "@/domain/issue/issueSource";
import { Button } from "@/presentation/components/ui/button";
import { KeyForm } from "@/presentation/features/settings/KeyForm";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";
import { useErrorText } from "@/presentation/hooks/useErrorText";

type IssueKeyRowProps = {
  level: SettingsLevel;
  projectId: string;
  source: IssueSource;
  /** Whose key it is. Null while the tracker did not say. */
  person: string | null;
  /** Why the tracker did not say. */
  problem: unknown;
};

/** The key of the person for the tracker. It is tried before it goes to the vault. */
export function IssueKeyRow({ level, projectId, source, person, problem }: IssueKeyRowProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const save = useSaveIssueKey(projectId);
  const [asked, setAsked] = useState(false);
  const { address, previousAddress } = source;
  const changed = source.key === "address_changed" && previousAddress !== null;
  const typing = asked || source.key === "missing";

  const text = changed ? (
    <span className="text-status-amber">
      {t("settings.issues.addressChanged", {
        before: addressHost(previousAddress),
        now: addressHost(address),
      })}
    </span>
  ) : problem && source.key === "kept" ? (
    <span className="text-destructive">{errorText(problem)}</span>
  ) : (
    t("settings.issues.keyText")
  );

  return (
    <SettingRow level={level} setting="issues.key" title={t("settings.issues.key")} text={text}>
      {typing ? (
        <KeyForm
          label={t("settings.issues.key")}
          placeholder={t("settings.issues.pasteKey")}
          action={t("settings.issues.connect")}
          busy={save.isPending}
          onSend={(key, onKept) =>
            save.mutate(
              { address, key },
              {
                onSuccess: () => {
                  onKept();
                  setAsked(false);
                },
              },
            )
          }
          data-testid="settings-issue-key"
        />
      ) : (
        <>
          {person && !problem ? (
            <span className="flex items-center gap-1.5 text-[13px] text-status-emerald">
              <Check className="size-3.5" aria-hidden />
              {t("settings.issues.connectedAs", { person })}
            </span>
          ) : null}
          {changed ? (
            <Button
              type="button"
              size="sm"
              disabled={save.isPending}
              onClick={() => save.mutate({ address, key: null })}
              data-testid="settings-issue-trust-address"
            >
              {t("settings.issues.useSameKey")}
            </Button>
          ) : null}
          <Button type="button" size="sm" variant="outline" onClick={() => setAsked(true)}>
            <KeyRound aria-hidden />
            {t("settings.issues.changeKey")}
          </Button>
        </>
      )}
    </SettingRow>
  );
}
