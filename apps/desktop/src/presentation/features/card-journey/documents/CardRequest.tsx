import { useEffect, useState } from "react";
import { useTranslation } from "react-i18next";
import { useUpdateCard } from "@/application/useCases/board/useUpdateCard";
import { Button } from "@/presentation/components/ui/button";
import { Label } from "@/presentation/components/ui/label";
import { Textarea } from "@/presentation/components/ui/textarea";

type CardRequestProps = { projectId: string; cardId: string; title: string; description: string };

/** The request in the words of a person: what the agent begins from. */
export function CardRequest({ projectId, cardId, title, description }: CardRequestProps) {
  const { t } = useTranslation();
  const update = useUpdateCard(projectId, cardId);
  const [draft, setDraft] = useState(description);
  useEffect(() => setDraft(description), [description]);
  const field = `card-request-${cardId}`;
  return (
    <section className="space-y-2">
      <Label htmlFor={field}>{t("cardJourney.request.title")}</Label>
      <Textarea
        id={field}
        rows={3}
        value={draft}
        placeholder={t("cardJourney.request.placeholder")}
        data-testid="card-request"
        onChange={(event) => setDraft(event.target.value)}
      />
      {draft === description ? null : (
        <Button
          size="sm"
          disabled={update.isPending}
          data-testid="card-request-save"
          onClick={() => update.mutate({ title, description: draft })}
        >
          {t("cardJourney.request.save")}
        </Button>
      )}
    </section>
  );
}
