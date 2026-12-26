import { CopyIcon } from "lucide-react";
import { useId } from "react";
import { useTranslation } from "react-i18next";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";

export function CopyField({ label, value }: { label: string; value: string }) {
  const { t } = useTranslation();
  const id = useId();
  return (
    <div className="space-y-2">
      <Label htmlFor={id}>{label}</Label>
      <div className="flex gap-2">
        <Input id={id} readOnly className="font-mono text-xs" value={value} />
        <Button
          variant="outline"
          size="icon"
          aria-label={t("mcp.action.copy", { what: label })}
          onClick={() => void navigator.clipboard.writeText(value)}
        >
          <CopyIcon aria-hidden="true" />
        </Button>
      </div>
    </div>
  );
}
