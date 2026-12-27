import { ExternalLink } from "lucide-react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import { Button } from "@/presentation/components/ui/button";

/** Opens the page of an issue in the browser of the person. */
export function OpenIssueButton({ page }: { page: string }) {
  const { t } = useTranslation();
  const { externalLinks } = useGateways();
  return (
    <Button type="button" size="sm" variant="outline" onClick={() => void externalLinks.open(page)}>
      <ExternalLink aria-hidden />
      {t("issues.openThere")}
    </Button>
  );
}
