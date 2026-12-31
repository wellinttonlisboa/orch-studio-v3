import { useNavigate } from "@tanstack/react-router";
import { Layers } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useListInitiatives } from "@/application/useCases/initiative/useListInitiatives";
import { IdeEmptyState } from "@/presentation/features/ide/IdeEmptyState";
import { InitiativeStatusPill } from "@/presentation/features/initiative/InitiativeStatusPill";
import { useFormats } from "@/presentation/hooks/useFormats";

/** Initiatives list hosted as an editor tab. */
export function InitiativesPage() {
  const { t } = useTranslation();
  const { dateTime } = useFormats();
  const navigate = useNavigate();
  const initiatives = useListInitiatives();

  if (initiatives.isPending) {
    return <p className="p-4 text-sm text-text-secondary">{t("state.loading")}</p>;
  }

  const rows = initiatives.data ?? [];
  if (rows.length === 0) {
    return (
      <IdeEmptyState
        testId="initiatives-empty"
        icon={Layers}
        title={t("initiatives.empty.title")}
        description={t("initiatives.empty.description")}
      />
    );
  }

  return (
    <section className="mx-auto w-full max-w-3xl space-y-3 p-4" data-testid="initiatives-page">
      <header>
        <h1 className="text-lg font-semibold">{t("nav.initiatives")}</h1>
        <p className="text-sm text-text-muted">
          {t("initiatives.page.count", { count: rows.length })}
        </p>
      </header>
      <ul className="space-y-2">
        {rows.map((initiative) => (
          <li key={initiative.id}>
            <button
              type="button"
              className="flex w-full items-center justify-between rounded-lg border border-border-hairline bg-surface-elevated px-3 py-2 text-left hover:bg-surface-interactive"
              data-testid={`initiative-row-${initiative.id}`}
              onClick={() =>
                void navigate({
                  to: "/initiatives/$initiativeId",
                  params: { initiativeId: initiative.id },
                })
              }
            >
              <span>
                <span className="block text-sm font-medium">{initiative.title}</span>
                <span className="text-[11px] text-text-muted">
                  {dateTime(initiative.createdAtUnixMs)}
                </span>
              </span>
              <InitiativeStatusPill status={initiative.status} />
            </button>
          </li>
        ))}
      </ul>
    </section>
  );
}
