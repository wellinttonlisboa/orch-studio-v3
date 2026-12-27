import { Link } from "@tanstack/react-router";
import { Plus } from "lucide-react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import { Empty, EmptyDescription, EmptyTitle } from "@/presentation/components/ui/empty";

/** Says how the first numbers come. */
export function NoUsage() {
  const { t } = useTranslation();
  return (
    <Card className="border-border-hairline p-0 shadow-none">
      <Empty className="gap-2" data-testid="usage-empty">
        <EmptyTitle className="text-base font-semibold">{t("usage.empty.title")}</EmptyTitle>
        <EmptyDescription>{t("usage.empty.text")}</EmptyDescription>
        <Button asChild size="sm" className="mt-2">
          <Link to="/sessions">
            <Plus aria-hidden />
            {t("usage.empty.start")}
          </Link>
        </Button>
      </Empty>
    </Card>
  );
}
