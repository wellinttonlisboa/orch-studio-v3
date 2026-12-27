import { ChevronDownIcon, ExternalLinkIcon, TerminalIcon, TriangleAlertIcon } from "lucide-react";
import { type FormEvent, type ReactNode, useState } from "react";
import { useTranslation } from "react-i18next";
import { useGateways } from "@/application/gateways";
import {
  isRegistryOptionFilled,
  type McpRegistryInput,
  type McpRegistryOption,
  type McpRegistryServer,
  registryRunLine,
  startingValues,
} from "@/domain/mcp/mcpRegistry";
import { BrandIcon } from "@/presentation/components/BrandIcon";
import { Button } from "@/presentation/components/ui/button";
import { DialogFooter } from "@/presentation/components/ui/dialog";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { Notice } from "@/presentation/components/ui/notice";
import { McpRegistryField } from "@/presentation/features/mcp/add/McpRegistryField";

/** Programs that run the packages, and where each one explains how to install it. */
const RUNNERS: Record<string, { name: string; page: string }> = {
  npx: { name: "Node.js", page: "https://nodejs.org/en/download" },
  uvx: { name: "uv", page: "https://docs.astral.sh/uv/getting-started/installation/" },
  docker: { name: "Docker", page: "https://docs.docker.com/get-started/get-docker/" },
};

type Props = {
  server: McpRegistryServer;
  pending: boolean;
  onBack: () => void;
  onManual: () => void;
  onSubmit: (option: McpRegistryOption, values: Record<string, string>) => void;
};

/** Shows where a server comes from and what will run, before anything does. */
export function McpRegistryReview({ server, pending, onBack, onManual, onSubmit }: Props) {
  const { t, i18n } = useTranslation();
  const { externalLinks } = useGateways();
  const [chosen, setChosen] = useState(0);
  const option = server.options[chosen];
  const [values, setValues] = useState(() => (option ? startingValues(option) : {}));

  const published = server.publishedAt ? new Date(server.publishedAt) : null;
  const date =
    published && !Number.isNaN(published.getTime())
      ? new Intl.DateTimeFormat(i18n.language, { dateStyle: "long" }).format(published)
      : null;
  const main = option?.inputs.filter((input) => input.required || input.secret) ?? [];
  const others = option?.inputs.filter((input) => !input.required && !input.secret) ?? [];
  const runner = RUNNERS[option?.transport.command ?? ""];
  const missing = option?.programMissing ? runner : undefined;
  const remote = option?.source === "remote";

  const field = (input: McpRegistryInput) => (
    <McpRegistryField
      key={input.id}
      input={input}
      value={values[input.id] ?? ""}
      onChange={(value) => setValues({ ...values, [input.id]: value })}
    />
  );
  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (option) onSubmit(option, values);
  };

  return (
    <form className="flex min-h-0 flex-1 flex-col gap-4" onSubmit={submit}>
      <div className="-mx-1 min-h-0 flex-1 space-y-4 overflow-y-auto px-1">
        <div className="flex items-center gap-3">
          <BrandIcon name={server.title} />
          <div className="min-w-0">
            <p className="text-sm text-text-secondary">{server.description}</p>
            <code className="text-xs break-all text-muted-foreground">{server.name}</code>
          </div>
        </div>
        <section className="overflow-hidden rounded-lg border bg-card text-[13px]">
          <h3 className="px-3.5 py-2.5 font-semibold">
            {t(`mcp.registry.review.${option ? (remote ? "remote" : "local") : "origin"}`)}
          </h3>
          <dl>
            {option && server.options.length > 1 ? (
              <Fact label={t("mcp.registry.review.way")}>
                <NativeSelect
                  aria-label={t("mcp.registry.review.way")}
                  value={chosen}
                  onChange={(event) => {
                    const next = Number(event.target.value);
                    const other = server.options[next];
                    setChosen(next);
                    if (other) setValues({ ...startingValues(other), ...values });
                  }}
                >
                  {server.options.map((own, at) => (
                    <NativeSelectOption key={registryRunLine(own, {})} value={at}>
                      {t(`mcp.registry.source.${own.source}`)}
                    </NativeSelectOption>
                  ))}
                </NativeSelect>
              </Fact>
            ) : null}
            {option ? (
              <Fact label={t(remote ? "mcp.registry.review.url" : "mcp.registry.review.command")}>
                <code className="break-all [font-variant-ligatures:none]">
                  {registryRunLine(option, values)}
                </code>
              </Fact>
            ) : null}
            <Fact label={t("mcp.registry.review.publisher")}>
              {t(`mcp.registry.review.by.${server.publisherKind}`, { name: server.publisher })}
              {date ? ` · ${t("mcp.registry.review.date", { date })}` : null}
            </Fact>
            {server.repository ? (
              <Fact label={t("mcp.registry.review.code")}>
                <button
                  type="button"
                  className="inline-flex items-center gap-1.5 text-left break-all text-accent-brand-bright underline underline-offset-2"
                  onClick={() => void externalLinks.open(server.repository ?? "")}
                >
                  {server.repository.replace("https://", "")}
                  <ExternalLinkIcon className="size-3.5 shrink-0" aria-hidden />
                </button>
              </Fact>
            ) : null}
          </dl>
          {option ? (
            <p className="flex items-center gap-2 border-t bg-status-amber/10 px-3.5 py-2.5">
              <TriangleAlertIcon className="size-3.5 shrink-0 text-status-amber" aria-hidden />
              {t(remote ? "mcp.registry.review.trustRemote" : "mcp.registry.review.trustLocal")}
            </p>
          ) : null}
        </section>
        {option ? null : (
          <Notice icon={TerminalIcon} tone="you" title={t("mcp.registry.unknownWay")}>
            {t("mcp.registry.review.unknown")}
          </Notice>
        )}
        {missing ? (
          <Notice
            icon={TerminalIcon}
            tone="you"
            title={t("mcp.registry.missing.title", { program: missing.name })}
            actions={
              <Button
                variant="outline"
                size="sm"
                onClick={() => void externalLinks.open(missing.page)}
              >
                <ExternalLinkIcon aria-hidden />
                {t("mcp.registry.missing.how")}
              </Button>
            }
          >
            {t("mcp.registry.missing.text", { program: missing.name })}
          </Notice>
        ) : null}
        {main.length ? <div className="grid gap-4 sm:grid-cols-2">{main.map(field)}</div> : null}
        {others.length ? (
          <details className="group rounded-lg border">
            <summary className="flex cursor-pointer list-none items-center gap-2 px-3.5 py-2.5 text-[13px]">
              <ChevronDownIcon
                className="size-3.5 shrink-0 transition-transform group-open:rotate-180"
                aria-hidden
              />
              <span className="shrink-0">
                {t("mcp.registry.review.others", { count: others.length })}
              </span>
              <span className="min-w-0 flex-1 truncate text-right text-muted-foreground">
                {others.map((input) => input.id).join(", ")}
              </span>
            </summary>
            <div className="grid gap-4 border-t p-3.5 sm:grid-cols-2">{others.map(field)}</div>
          </details>
        ) : null}
      </div>
      <DialogFooter>
        <Button variant="outline" onClick={onBack}>
          {t("mcp.action.back")}
        </Button>
        {option ? (
          <Button
            type="submit"
            animatedIcon="plus"
            disabled={!isRegistryOptionFilled(option, values) || pending}
          >
            {t(missing ? "mcp.registry.missing.anyway" : "mcp.action.addAndCheck")}
          </Button>
        ) : (
          <Button onClick={onManual}>{t("mcp.registry.manually")}</Button>
        )}
      </DialogFooter>
    </form>
  );
}

function Fact({ label, children }: { label: string; children: ReactNode }) {
  return (
    <div className="grid grid-cols-[7.5rem_minmax(0,1fr)] items-center gap-3 border-t px-3.5 py-2.5">
      <dt className="text-muted-foreground">{label}</dt>
      <dd className="min-w-0">{children}</dd>
    </div>
  );
}
