import { useEffect, useRef } from "react";
import { useTranslation } from "react-i18next";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import { useGateways } from "@/application/gateways";
import { useMcpCatalog } from "@/application/useCases/mcp/useMcpCatalog";
import { useMcpSignIn } from "@/application/useCases/mcp/useMcpSignIn";
import type { McpServerOverview } from "@/domain/mcp/mcp";
import { mcpAddress } from "@/domain/mcp/mcpServerFilter";
import { mcpServerRef } from "@/domain/mcp/mcpServerRef";
import { BrandIcon } from "@/presentation/components/BrandIcon";
import { Alert, AlertDescription, AlertTitle } from "@/presentation/components/ui/alert";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { RequestErrorText } from "@/presentation/features/mcp/RequestErrorText";
import { McpAppForm } from "@/presentation/features/mcp/signIn/McpAppForm";
import { McpOtherComputer } from "@/presentation/features/mcp/signIn/McpOtherComputer";

const APP_REQUIRED = "mcp.app_required";

type Props = {
  server: McpServerOverview;
  icon: string | null;
  onSignedIn: () => void;
  onClose: () => void;
};

export function McpSignInDialog({ server, icon, onSignedIn, onClose }: Props) {
  const { t } = useTranslation();
  const { externalLinks } = useGateways();
  const catalog = useMcpCatalog();
  const { begin, progress, finish, cancel } = useMcpSignIn(mcpServerRef(server));
  const name = server.displayName;
  const state = progress?.state;

  const start = (app: { clientId: string; clientSecret: string } | null) =>
    begin.mutate({
      clientId: app?.clientId ?? null,
      clientSecret: app?.clientSecret ?? null,
      doneTitle: t("mcp.signIn.page.doneTitle", { name }),
      doneText: t("mcp.signIn.page.doneText"),
      failedTitle: t("mcp.signIn.page.failedTitle"),
      failedText: t("mcp.signIn.page.failedText"),
    });

  // Starts one tick later: a dialog that mounts twice in development starts a single sign-in.
  // biome-ignore lint/correctness/useExhaustiveDependencies: only when the dialog opens
  useEffect(() => {
    const timer = window.setTimeout(() => start(null));
    return () => window.clearTimeout(timer);
  }, []);

  const told = useRef(false);
  useEffect(() => {
    if (state !== "done" || told.current) return;
    told.current = true;
    onSignedIn();
  }, [state, onSignedIn]);

  const close = () => {
    if (state === "waiting") cancel.mutate();
    onClose();
  };

  const body = begin.error instanceof HttpRequestError ? begin.error.body : null;
  const redirect = body?.code === APP_REQUIRED ? (body.subject ?? "") : null;
  const setupUrl = catalog.data?.find(
    (entry) => mcpAddress(entry) === mcpAddress(server),
  )?.setupUrl;

  return (
    <Dialog open onOpenChange={(open) => !open && close()}>
      <DialogContent>
        <DialogHeader className="flex-row items-center gap-3">
          <BrandIcon name={name} slug={icon} />
          <div className="min-w-0 space-y-1 text-left">
            <DialogTitle>{t("mcp.signIn.title", { name })}</DialogTitle>
            <DialogDescription className="truncate font-mono text-xs">
              {mcpAddress(server)}
            </DialogDescription>
          </div>
        </DialogHeader>
        {redirect !== null ? (
          <McpAppForm
            name={name}
            redirect={redirect}
            setupUrl={setupUrl ?? null}
            pending={begin.isPending}
            onSubmit={start}
          />
        ) : begin.isError ? (
          <Alert variant="destructive">
            <AlertTitle>{t("mcp.signIn.notStarted")}</AlertTitle>
            <AlertDescription>
              <RequestErrorText error={begin.error} />
            </AlertDescription>
          </Alert>
        ) : state === "failed" || state === "cancelled" ? (
          <Alert variant="destructive">
            <AlertTitle>{t(`mcp.signIn.${state}`)}</AlertTitle>
            <AlertDescription>
              <p>{t("mcp.signIn.tryAgain")}</p>
              {progress?.detail ? (
                <p className="font-mono text-xs break-all">{progress.detail}</p>
              ) : null}
            </AlertDescription>
          </Alert>
        ) : (
          <p role="status" className="text-sm">
            {t(`mcp.signIn.${state ?? "starting"}`, { name })}
          </p>
        )}
        {state === "waiting" && progress ? (
          <McpOtherComputer
            link={progress.link}
            error={finish.error}
            pending={finish.isPending}
            onFinish={(address) => finish.mutate(address)}
          />
        ) : null}
        <DialogFooter>
          {state === "waiting" && progress ? (
            <Button variant="outline" onClick={() => void externalLinks.open(progress.link)}>
              {t("mcp.signIn.openAgain")}
            </Button>
          ) : null}
          {state === "failed" || state === "cancelled" || (begin.isError && redirect === null) ? (
            <Button animatedIcon="refresh" onClick={() => start(null)}>
              {t("mcp.signIn.again")}
            </Button>
          ) : null}
          <Button variant={state === "done" ? "default" : "ghost"} onClick={close}>
            {t(state === "done" ? "mcp.action.finish" : "action.cancel")}
          </Button>
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}
