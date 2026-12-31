import { createFileRoute } from "@tanstack/react-router";
import { useTranslation } from "react-i18next";
import { ChangesPanel } from "@/presentation/components/ChangesPanel";

export const Route = createFileRoute("/changes")({
  component: ChangesPage,
});

function ChangesPage() {
  const { t } = useTranslation();
  return (
    <section className="mx-auto max-w-4xl space-y-3">
      <h1 className="text-lg font-semibold">{t("nav.changes")}</h1>
      <ChangesPanel />
    </section>
  );
}
