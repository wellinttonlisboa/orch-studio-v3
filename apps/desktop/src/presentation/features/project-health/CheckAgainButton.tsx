import { useTranslation } from "react-i18next";
import { useCheckAgain } from "@/application/useCases/doctor/useCheckAgain";
import { Button } from "@/presentation/components/ui/button";
import { Spinner } from "@/presentation/components/ui/spinner";

type CheckAgainButtonProps = { projectId: string | null; className?: string };

/** Looks at everything again. */
export function CheckAgainButton({ projectId, className }: CheckAgainButtonProps) {
  const { t } = useTranslation();
  const again = useCheckAgain(projectId);
  return (
    <Button
      variant="ghost"
      size="sm"
      className={className}
      animatedIcon={again.isPending ? undefined : "refresh"}
      disabled={again.isPending}
      aria-label={t("health.again")}
      title={t("health.again")}
      data-testid="health-again"
      onClick={() => again.mutate()}
    >
      {again.isPending ? <Spinner className="size-4" /> : t("health.again")}
    </Button>
  );
}
