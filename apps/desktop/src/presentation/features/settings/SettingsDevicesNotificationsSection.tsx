import { useMutation, useQuery, useQueryClient } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { useActiveProject } from "@/application/useCases/useActiveProject";
import type { AttentionItem } from "@/domain/notifications/attentionItem";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";

function mutationErrorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error);
}

function formatUnixMs(unixMs: number | null, locale: string, neverLabel: string): string {
  if (unixMs == null) {
    return neverLabel;
  }
  return new Intl.DateTimeFormat(locale, { dateStyle: "medium", timeStyle: "short" }).format(
    new Date(unixMs),
  );
}

export function SettingsDevicesNotificationsSection() {
  const { t, i18n } = useTranslation();
  const { devices, readModel, notifications } = useGateways();
  const { activeProjectId } = useActiveProject();
  const queryClient = useQueryClient();

  const devicesQuery = useQuery({
    queryKey: ["devices", devices.kind],
    queryFn: () => devices.listDevices(),
  });

  const indexQuery = useQuery({
    queryKey: ["readModel", "status", readModel.kind],
    queryFn: () => readModel.getStatus(),
  });

  const attentionQuery = useQuery({
    queryKey: ["attention", notifications.kind],
    queryFn: () => notifications.listAttentionFeed(),
  });

  const pairingMutation = useMutation({
    mutationFn: () => devices.createPairingCode(),
  });

  const revokeMutation = useMutation({
    mutationFn: (deviceId: string) => devices.revokeDevice(deviceId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["devices"] });
    },
  });

  const rebuildMutation = useMutation({
    mutationFn: () => readModel.rebuild(activeProjectId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["readModel"] });
    },
  });

  const ackMutation = useMutation({
    mutationFn: (itemId: string) => notifications.acknowledgeAttentionItem(itemId),
    onSuccess: () => {
      void queryClient.invalidateQueries({ queryKey: ["attention"] });
    },
  });

  const openAttention = (items: AttentionItem[] | undefined) =>
    (items ?? []).filter((item) => item.acknowledgedAtUnixMs == null);

  const indexStatus = indexQuery.data;
  const pairedDevices = (devicesQuery.data ?? []).filter(
    (device) => device.revokedAtUnixMs == null,
  );

  return (
    <div className="space-y-4 rounded-lg border border-border-hairline bg-surface-2 p-4">
      <h2 className="text-sm font-medium text-text-primary">
        {t("settings.devicesNotifications.title")}
      </h2>
      <p className="text-sm text-text-secondary">{t("settings.devicesNotifications.subtitle")}</p>

      <Subsection title={t("settings.devices.pairing.title")}>
        <Button
          variant="outline"
          size="sm"
          animatedIcon="refresh"
          onClick={() => pairingMutation.mutate()}
          disabled={pairingMutation.isPending}
        >
          {t("settings.devices.pairing.generate")}
        </Button>
        {pairingMutation.data ? (
          <div className="mt-3 space-y-1 rounded-md border border-border-hairline bg-surface-1 p-3">
            <p className="font-mono text-2xl tracking-widest text-text-primary">
              {pairingMutation.data.code}
            </p>
            <p className="text-xs text-text-secondary">
              {t("settings.devices.pairing.expires", {
                time: formatUnixMs(
                  pairingMutation.data.expiresAtUnixMs,
                  i18n.language,
                  t("settings.common.never"),
                ),
              })}
            </p>
          </div>
        ) : null}
        {pairingMutation.isError ? (
          <p className="mt-2 text-sm text-destructive" role="alert">
            {mutationErrorMessage(pairingMutation.error)}
          </p>
        ) : null}
      </Subsection>

      <Subsection title={t("settings.devices.list.title")}>
        {devicesQuery.isLoading ? (
          <p className="text-sm text-text-secondary">{t("settings.devices.list.loading")}</p>
        ) : null}
        {!devicesQuery.isLoading && pairedDevices.length === 0 ? (
          <p className="text-sm text-text-secondary">{t("settings.devices.list.empty")}</p>
        ) : null}
        <ul className="space-y-2">
          {pairedDevices.map((device) => (
            <li
              key={device.id}
              className="flex flex-wrap items-center justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
            >
              <div>
                <p className="font-medium text-text-primary">{device.name}</p>
                <p className="text-xs text-text-secondary">
                  {device.platform} · {device.id}
                </p>
              </div>
              <div className="flex items-center gap-2">
                {device.revokedAtUnixMs != null ? (
                  <Badge variant="secondary">{t("settings.devices.list.revoked")}</Badge>
                ) : (
                  <Button
                    variant="outline"
                    size="sm"
                    animatedIcon="refresh"
                    onClick={() => revokeMutation.mutate(device.id)}
                    disabled={revokeMutation.isPending}
                  >
                    {t("settings.devices.list.revoke")}
                  </Button>
                )}
              </div>
            </li>
          ))}
        </ul>
        {revokeMutation.isError ? (
          <p className="text-sm text-destructive" role="alert">
            {mutationErrorMessage(revokeMutation.error)}
          </p>
        ) : null}
        {devicesQuery.isError ? (
          <p className="text-sm text-destructive" role="alert">
            {mutationErrorMessage(devicesQuery.error)}
          </p>
        ) : null}
      </Subsection>

      <Subsection title={t("settings.index.title")}>
        {indexStatus ? (
          <dl className="grid gap-2 text-sm sm:grid-cols-2">
            <Stat
              label={t("settings.index.schemaVersion")}
              value={String(indexStatus.schemaVersion)}
            />
            <Stat
              label={t("settings.index.lastRebuilt")}
              value={formatUnixMs(
                indexStatus.lastRebuiltUnixMs,
                i18n.language,
                t("settings.common.never"),
              )}
            />
            <Stat
              label={t("settings.index.projectCount")}
              value={String(indexStatus.projectCount)}
            />
            <Stat label={t("settings.index.cardCount")} value={String(indexStatus.cardCount)} />
            <Stat label={t("settings.index.sprintCount")} value={String(indexStatus.sprintCount)} />
            <Stat
              label={t("settings.index.knowledgeCount")}
              value={String(indexStatus.knowledgeCount)}
            />
            <Stat label={t("settings.index.skillCount")} value={String(indexStatus.skillCount)} />
          </dl>
        ) : (
          <p className="text-sm text-text-secondary">{t("settings.index.loading")}</p>
        )}
        <Button
          className="mt-3"
          variant="outline"
          size="sm"
          animatedIcon="refresh"
          onClick={() => rebuildMutation.mutate()}
          disabled={rebuildMutation.isPending}
        >
          {t("settings.index.rebuild")}
        </Button>
        {rebuildMutation.isError ? (
          <p className="mt-2 text-sm text-destructive" role="alert">
            {mutationErrorMessage(rebuildMutation.error)}
          </p>
        ) : null}
        {indexQuery.isError ? (
          <p className="mt-2 text-sm text-destructive" role="alert">
            {mutationErrorMessage(indexQuery.error)}
          </p>
        ) : null}
      </Subsection>

      <Subsection title={t("settings.attention.title")}>
        {attentionQuery.isLoading ? (
          <p className="text-sm text-text-secondary">{t("settings.attention.loading")}</p>
        ) : null}
        <ul className="space-y-2">
          {openAttention(attentionQuery.data).map((item) => (
            <li
              key={item.id}
              className="flex flex-wrap items-start justify-between gap-2 rounded-md border border-border-hairline px-3 py-2 text-sm"
            >
              <div>
                <p className="font-medium text-text-primary">{item.title}</p>
                <p className="text-xs text-text-secondary">
                  {t(`settings.attention.kind.${item.kind}`)} · {item.projectId}
                </p>
              </div>
              <Button
                variant="outline"
                size="sm"
                animatedIcon="check"
                onClick={() => ackMutation.mutate(item.id)}
                disabled={ackMutation.isPending}
              >
                {t("settings.attention.acknowledge")}
              </Button>
            </li>
          ))}
        </ul>
        {!attentionQuery.isLoading && openAttention(attentionQuery.data).length === 0 ? (
          <p className="text-sm text-text-secondary">{t("settings.attention.empty")}</p>
        ) : null}
        {attentionQuery.isError ? (
          <p className="text-sm text-destructive" role="alert">
            {mutationErrorMessage(attentionQuery.error)}
          </p>
        ) : null}
        {ackMutation.isError ? (
          <p className="text-sm text-destructive" role="alert">
            {mutationErrorMessage(ackMutation.error)}
          </p>
        ) : null}
      </Subsection>
    </div>
  );
}

function Subsection({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div className="space-y-2 border-t border-border-hairline pt-4 first:border-t-0 first:pt-0">
      <h3 className="text-xs font-semibold uppercase tracking-wide text-text-secondary">{title}</h3>
      {children}
    </div>
  );
}

function Stat({ label, value }: { label: string; value: string }) {
  return (
    <div className="flex justify-between gap-2 rounded-md bg-surface-1 px-2 py-1">
      <dt className="text-text-secondary">{label}</dt>
      <dd className="font-medium text-text-primary">{value}</dd>
    </div>
  );
}
