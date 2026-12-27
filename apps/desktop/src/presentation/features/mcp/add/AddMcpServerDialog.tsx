import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useSaveMcpServer } from "@/application/useCases/mcp/useSaveMcpServer";
import type { McpCatalogEntry, McpServer } from "@/domain/mcp/mcp";
import { inputFromRegistry, type McpRegistryServer } from "@/domain/mcp/mcpRegistry";
import { emptyMcpServerDraft, inputFromDraft, isDraftComplete } from "@/domain/mcp/mcpServerDraft";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Label } from "@/presentation/components/ui/label";
import { NativeSelect, NativeSelectOption } from "@/presentation/components/ui/native-select";
import { Tabs, TabsContent, TabsList, TabsTrigger } from "@/presentation/components/ui/tabs";
import { McpCatalogGrid } from "@/presentation/features/mcp/add/McpCatalogGrid";
import { McpCatalogValues } from "@/presentation/features/mcp/add/McpCatalogValues";
import { McpJsonField } from "@/presentation/features/mcp/add/McpJsonField";
import { McpRegistryReview } from "@/presentation/features/mcp/add/McpRegistryReview";
import { McpRegistrySearch } from "@/presentation/features/mcp/add/McpRegistrySearch";
import { McpServerFields } from "@/presentation/features/mcp/McpServerFields";

type Mode = "catalog" | "registry" | "manual" | "json";

type Props = {
  projectId: string | null;
  servers: McpServer[];
  onClose: () => void;
  onAdded: (server: McpServer) => void;
};

export function AddMcpServerDialog({ projectId, servers, onClose, onAdded }: Props) {
  const { t } = useTranslation();
  const save = useSaveMcpServer();
  const [mode, setMode] = useState<Mode>("catalog");
  const [scope, setScope] = useState<McpServer["scopeKind"]>("global");
  const [asking, setAsking] = useState<McpCatalogEntry | null>(null);
  const [found, setFound] = useState<McpRegistryServer | null>(null);
  const [search, setSearch] = useState("");
  const [draft, setDraft] = useState(emptyMcpServerDraft);

  const target = scope === "project" ? projectId : null;
  const taken = servers.filter((server) => server.scopeKind === scope).map((server) => server.id);
  const picked = found?.title ?? asking?.name;
  const manually = () => {
    setFound(null);
    setMode("manual");
  };
  const added = { onSuccess: onAdded };
  const addEntry = (entry: McpCatalogEntry, values: Record<string, string> = {}) =>
    save.mutate({ mode: "catalog", projectId: target, entryId: entry.id, values }, added);

  return (
    <Dialog open onOpenChange={(open) => !open && onClose()}>
      <DialogContent className="flex h-[min(85vh,46rem)] flex-col sm:max-w-4xl">
        <DialogHeader>
          <DialogTitle>
            {picked ? t("mcp.add.named", { name: picked }) : t("mcp.add.title")}
          </DialogTitle>
          <DialogDescription>
            {found
              ? t("mcp.registry.review.text")
              : asking
                ? t(`mcp.catalog.${asking.id}`)
                : t("mcp.add.text")}
          </DialogDescription>
        </DialogHeader>
        {found ? (
          <McpRegistryReview
            server={found}
            pending={save.isPending}
            onBack={() => setFound(null)}
            onManual={manually}
            onSubmit={(option, values) => {
              const input = inputFromRegistry(found, option, values, taken);
              save.mutate({ mode: "add", projectId: target, input }, added);
            }}
          />
        ) : asking ? (
          <McpCatalogValues
            entry={asking}
            pending={save.isPending}
            onBack={() => setAsking(null)}
            onSubmit={(values) => addEntry(asking, values)}
          />
        ) : (
          <Tabs
            value={mode}
            className="min-h-0 flex-1"
            onValueChange={(next) => setMode(next as Mode)}
          >
            <div className="flex flex-wrap items-center gap-3">
              <TabsList>
                <TabsTrigger value="catalog">{t("mcp.add.catalog")}</TabsTrigger>
                <TabsTrigger value="registry">{t("mcp.add.registry")}</TabsTrigger>
                <TabsTrigger value="manual">{t("mcp.add.manual")}</TabsTrigger>
                <TabsTrigger value="json">{t("mcp.add.json")}</TabsTrigger>
              </TabsList>
              <span className="flex-1" />
              <Label htmlFor="mcp-add-scope">{t("mcp.add.scope")}</Label>
              <NativeSelect
                id="mcp-add-scope"
                value={scope}
                onChange={(event) => setScope(event.target.value as McpServer["scopeKind"])}
              >
                <NativeSelectOption value="global">{t("mcp.scope.global")}</NativeSelectOption>
                <NativeSelectOption value="project" disabled={!projectId}>
                  {t("mcp.scope.project")}
                </NativeSelectOption>
              </NativeSelect>
            </div>
            <TabsContent value="catalog" className="flex min-h-0 flex-col gap-3">
              <McpCatalogGrid
                taken={taken}
                pending={save.isPending}
                onPick={(entry) => (entry.inputs.length ? setAsking(entry) : addEntry(entry))}
              />
            </TabsContent>
            <TabsContent value="registry" className="flex min-h-0 flex-col gap-3">
              <McpRegistrySearch
                text={search}
                onType={setSearch}
                onPick={setFound}
                onManual={manually}
                onRecommended={() => setMode("catalog")}
              />
            </TabsContent>
            <TabsContent value="manual" className="flex min-h-0 flex-col gap-4">
              <div className="-mx-1 min-h-0 flex-1 overflow-y-auto px-1">
                <McpServerFields draft={draft} onChange={setDraft} />
              </div>
              <DialogFooter>
                <Button
                  animatedIcon="plus"
                  disabled={!isDraftComplete(draft) || save.isPending}
                  onClick={() =>
                    save.mutate(
                      { mode: "add", projectId: target, input: inputFromDraft(draft) },
                      added,
                    )
                  }
                >
                  {t("mcp.action.addAndCheck")}
                </Button>
              </DialogFooter>
            </TabsContent>
            <TabsContent value="json" className="flex min-h-0 flex-col gap-4">
              <McpJsonField
                onRead={(read) => {
                  setDraft(read);
                  setMode("manual");
                }}
              />
            </TabsContent>
          </Tabs>
        )}
      </DialogContent>
    </Dialog>
  );
}
