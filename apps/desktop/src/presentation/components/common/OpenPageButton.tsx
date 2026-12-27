import { ExternalLink } from "lucide-react";
import { useGateways } from "@/application/gateways";
import { Button } from "@/presentation/components/ui/button";

/** Opens a page of another service in the browser of the person. */
export function OpenPageButton({ page, label }: { page: string; label: string }) {
  const { externalLinks } = useGateways();
  return (
    <Button type="button" size="sm" variant="outline" onClick={() => void externalLinks.open(page)}>
      <ExternalLink aria-hidden />
      {label}
    </Button>
  );
}
