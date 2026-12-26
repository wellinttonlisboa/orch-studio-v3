import { useTranslation } from "react-i18next";
import type { McpServerStatus } from "@/domain/mcp/mcp";
import { Badge } from "@/presentation/components/ui/badge";

const variants: Record<McpServerStatus, "default" | "secondary" | "destructive" | "outline"> = {
  ready: "default",
  off: "secondary",
  missing_key: "outline",
  needs_sign_in: "outline",
  unchecked: "outline",
  failed: "destructive",
};

export function McpStatusBadge({ status }: { status: McpServerStatus }) {
  const { t } = useTranslation();
  return <Badge variant={variants[status]}>{t(`mcp.status.${status}`)}</Badge>;
}
