import { Check, KeyRound, RefreshCw } from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useProjectHost } from "@/application/useCases/mergeRequest/useProjectHost";
import { useSaveHostKey } from "@/application/useCases/mergeRequest/useSaveHostKey";
import type { ProjectHost } from "@/domain/mergeRequest/projectHost";
import { RequestErrorText } from "@/presentation/components/RequestErrorText";
import { Button } from "@/presentation/components/ui/button";
import { KeyForm } from "@/presentation/features/settings/KeyForm";
import { SettingGroup } from "@/presentation/features/settings/SettingGroup";
import { SettingRow } from "@/presentation/features/settings/SettingRow";
import type { SettingsLevel } from "@/presentation/features/settings/settingsLevel";

type CodeHostSettingsProps = { level: SettingsLevel; projectId: string };

/** The server where the project lives, and how the person enters there. */
export function CodeHostSettings({ level, projectId }: CodeHostSettingsProps) {
  const { t } = useTranslation();
  const { data: host, error, isFetching, refetch } = useProjectHost(projectId);
  if (!host) {
    return (
      <p className="text-sm text-text-secondary" role="status">
        {error ? <RequestErrorText error={error} /> : t("state.loading")}
      </p>
    );
  }
  return (
    <SettingGroup
      title={t("settings.codeHost.access")}
      place="computer"
      data-testid="settings-code-host"
    >
      <SettingRow
        level={level}
        setting="codeHost.address"
        title={t("settings.codeHost.project")}
        text={
          host.encrypted ? (
            t("settings.codeHost.projectText", { remote: host.remote })
          ) : (
            <span className="text-status-amber">{t("settings.codeHost.notEncrypted")}</span>
          )
        }
      >
        <span className="font-mono text-[13px] break-all">
          {host.name}/{host.path}
        </span>
      </SettingRow>
      <SettingRow
        level={level}
        setting="codeHost.cli"
        title={t("settings.codeHost.cli")}
        text={t(host.hasCli ? "settings.codeHost.cliText" : "settings.codeHost.cliMissing")}
      >
        {host.signIn === "cli" ? (
          <SignedIn person={host.person} />
        ) : (
          <>
            {host.hasCli ? (
              <code className="rounded bg-surface-interactive px-2 py-1 font-mono text-xs">
                glab auth login --hostname {host.name}
              </code>
            ) : null}
            <Button
              type="button"
              size="sm"
              variant="outline"
              disabled={isFetching}
              onClick={() => void refetch()}
            >
              <RefreshCw className={isFetching ? "animate-spin" : undefined} aria-hidden />
              {t("settings.codeHost.checkAgain")}
            </Button>
          </>
        )}
      </SettingRow>
      <HostKeyRow key={host.address} level={level} projectId={projectId} host={host} />
    </SettingGroup>
  );
}

function SignedIn({ person }: { person: string | null }) {
  const { t } = useTranslation();
  return (
    <span className="flex items-center gap-1.5 text-[13px] text-status-emerald">
      <Check className="size-3.5" aria-hidden />
      {t("settings.codeHost.signedInAs", { person: person ?? "" })}
    </span>
  );
}

type HostKeyRowProps = { level: SettingsLevel; projectId: string; host: ProjectHost };

/** The key of the person for the server. It is tried before it goes to the vault. */
function HostKeyRow({ level, projectId, host }: HostKeyRowProps) {
  const { t } = useTranslation();
  const save = useSaveHostKey(projectId);
  const [asked, setAsked] = useState(false);
  const { problem } = host;
  const text = problem ? (
    <span className="text-destructive">
      {t([`errors.${problem.code}`, "errors.unexpected"], { subject: problem.subject })}
    </span>
  ) : (
    t(host.signIn === "cli" ? "settings.codeHost.keyNotNeeded" : "settings.codeHost.keyText")
  );
  return (
    <SettingRow level={level} setting="codeHost.key" title={t("settings.codeHost.key")} text={text}>
      {asked ? (
        <KeyForm
          label={t("settings.codeHost.key")}
          placeholder={t("settings.codeHost.pasteKey")}
          action={t("settings.codeHost.connect")}
          busy={save.isPending}
          onSend={(key, onKept) =>
            save.mutate(
              { address: host.address, key },
              {
                onSuccess: () => {
                  onKept();
                  setAsked(false);
                },
              },
            )
          }
          data-testid="settings-code-host-key"
        />
      ) : (
        <>
          {host.signIn === "key" && !problem ? <SignedIn person={host.person} /> : null}
          <Button type="button" size="sm" variant="outline" onClick={() => setAsked(true)}>
            <KeyRound aria-hidden />
            {t(host.signIn === "key" ? "settings.codeHost.changeKey" : "settings.codeHost.addKey")}
          </Button>
        </>
      )}
    </SettingRow>
  );
}
