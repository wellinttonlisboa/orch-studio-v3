import { useState } from "react";
import { useTranslation } from "react-i18next";
import type { RegistryLayer } from "@/domain/registry/registryLayer";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Input } from "@/presentation/components/ui/input";
import { Label } from "@/presentation/components/ui/label";
import { RegistryLayerPicker } from "@/presentation/features/registry/RegistryLayerPicker";

type AddRegistryDialogProps = {
  open: boolean;
  onOpenChange: (open: boolean) => void;
  onAdd: (input: { url: string; gitRef: string; layer: RegistryLayer; name: string }) => void;
  pending: boolean;
};

/** Add a git registry: URL, ref, and layer. */
export function AddRegistryDialog({ open, onOpenChange, onAdd, pending }: AddRegistryDialogProps) {
  const { t } = useTranslation();
  const [url, setUrl] = useState("");
  const [gitRef, setGitRef] = useState("");
  const [name, setName] = useState("");
  const [layer, setLayer] = useState<RegistryLayer>("organization");

  return (
    <Dialog open={open} onOpenChange={onOpenChange}>
      <DialogContent data-testid="registry-add-dialog">
        <DialogHeader>
          <DialogTitle>{t("registry.add.title")}</DialogTitle>
        </DialogHeader>
        <div className="space-y-3">
          <div className="space-y-1.5">
            <Label htmlFor="registry-add-url">{t("registry.add.url")}</Label>
            <Input
              id="registry-add-url"
              data-testid="registry-add-url"
              value={url}
              onChange={(event) => setUrl(event.target.value)}
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="registry-add-ref">{t("registry.add.ref")}</Label>
            <Input
              id="registry-add-ref"
              data-testid="registry-add-ref"
              value={gitRef}
              onChange={(event) => setGitRef(event.target.value)}
            />
          </div>
          <div className="space-y-1.5">
            <Label htmlFor="registry-add-name">{t("registry.add.name")}</Label>
            <Input
              id="registry-add-name"
              data-testid="registry-add-name"
              value={name}
              onChange={(event) => setName(event.target.value)}
            />
          </div>
          <div className="space-y-1.5">
            <Label>{t("registry.add.layer")}</Label>
            <RegistryLayerPicker value={layer} onChange={setLayer} />
          </div>
        </div>
        <DialogFooter>
          <Button type="button" variant="outline" onClick={() => onOpenChange(false)}>
            {t("registry.add.cancel")}
          </Button>
          <Button
            type="button"
            data-testid="registry-add-submit"
            disabled={pending || url.trim() === "" || gitRef.trim() === ""}
            onClick={() =>
              onAdd({ url: url.trim(), gitRef: gitRef.trim(), layer, name: name.trim() })
            }
          >
            {t("registry.add.submit")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
