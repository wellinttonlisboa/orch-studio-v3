import {
  GitBranch,
  GitCommitHorizontal,
  RefreshCw,
  RotateCcw,
  Sparkles,
  Upload,
} from "lucide-react";
import { useState } from "react";
import { useTranslation } from "react-i18next";
import { useAmendCardGit } from "@/application/useCases/cardGit/useAmendCardGit";
import { useCommitAndPushCardGit } from "@/application/useCases/cardGit/useCommitAndPushCardGit";
import { useCommitCardGit } from "@/application/useCases/cardGit/useCommitCardGit";
import { useDiscardCardGitFiles } from "@/application/useCases/cardGit/useDiscardCardGitFiles";
import { useFetchCardGit } from "@/application/useCases/cardGit/useFetchCardGit";
import { useGenerateCardGitMessage } from "@/application/useCases/cardGit/useGenerateCardGitMessage";
import { useOpenCardGitPr } from "@/application/useCases/cardGit/useOpenCardGitPr";
import { usePullCardGit } from "@/application/useCases/cardGit/usePullCardGit";
import { usePushCardGit } from "@/application/useCases/cardGit/usePushCardGit";
import { useStageCardGitFiles } from "@/application/useCases/cardGit/useStageCardGitFiles";
import { useSyncCardGit } from "@/application/useCases/cardGit/useSyncCardGit";
import { useUnstageCardGitFiles } from "@/application/useCases/cardGit/useUnstageCardGitFiles";
import { type CardGitStatus, cardGitFilesIn } from "@/domain/cardGit/cardGitStatus";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import { Card } from "@/presentation/components/ui/card";
import {
  DropdownMenu,
  DropdownMenuContent,
  DropdownMenuItem,
  DropdownMenuTrigger,
} from "@/presentation/components/ui/dropdown-menu";
import { Input } from "@/presentation/components/ui/input";
import { Textarea } from "@/presentation/components/ui/textarea";
import { CardGitDiscardDialog } from "@/presentation/features/card-git/CardGitDiscardDialog";
import { CardGitFileRow } from "@/presentation/features/card-git/CardGitFileRow";
import { CardGitForcePushDialog } from "@/presentation/features/card-git/CardGitForcePushDialog";
import { useErrorText } from "@/presentation/hooks/useErrorText";
import { cn } from "@/presentation/lib/cn";

type CardGitPanelProps = {
  projectId: string;
  cardId: string;
  cardTitle: string;
  status: CardGitStatus;
  selectedPath: string | null;
  onSelectPath: (path: string) => void;
  className?: string;
};

const panelCard = "gap-2 rounded-lg border border-border-hairline bg-card py-3 shadow-none";

/** Git actions of one card worktree, matching the approved Git panel. */
export function CardGitPanel({
  projectId,
  cardId,
  cardTitle,
  status,
  selectedPath,
  onSelectPath,
  className,
}: CardGitPanelProps) {
  const { t } = useTranslation();
  const errorText = useErrorText();
  const stage = useStageCardGitFiles(projectId, cardId);
  const unstage = useUnstageCardGitFiles(projectId, cardId);
  const discard = useDiscardCardGitFiles(projectId, cardId);
  const commit = useCommitCardGit(projectId, cardId);
  const amend = useAmendCardGit(projectId, cardId);
  const commitAndPush = useCommitAndPushCardGit(projectId, cardId);
  const push = usePushCardGit(projectId, cardId);
  const pull = usePullCardGit(projectId, cardId);
  const fetchRemote = useFetchCardGit(projectId, cardId);
  const sync = useSyncCardGit(projectId, cardId);
  const generate = useGenerateCardGitMessage(projectId, cardId);
  const openPr = useOpenCardGitPr(projectId, cardId);
  const [message, setMessage] = useState("");
  const [prTitle, setPrTitle] = useState(`${status.humanId}: ${cardTitle}`);
  const [prBody, setPrBody] = useState(t("cardGit.prHint"));
  const [draft, setDraft] = useState(false);
  const [discardPath, setDiscardPath] = useState<string | null | undefined>(undefined);
  const [forceOpen, setForceOpen] = useState(false);

  const staged = cardGitFilesIn(status, "staged");
  const unstaged = [...cardGitFilesIn(status, "unstaged"), ...cardGitFilesIn(status, "untracked")];
  const busy =
    stage.isPending ||
    unstage.isPending ||
    discard.isPending ||
    commit.isPending ||
    push.isPending ||
    sync.isPending;

  const runCommit = async () => {
    const trimmed = message.trim();
    if (!trimmed) {
      return;
    }
    await commit.mutateAsync(trimmed);
    setMessage("");
  };

  return (
    <aside
      className={cn(
        "flex shrink-0 flex-col gap-2 overflow-y-auto bg-surface-docked p-2",
        className ?? "w-80",
      )}
      data-testid="card-git-panel"
    >
      <Card className={panelCard}>
        <div className="flex items-start justify-between gap-2 px-3">
          <p className="truncate font-mono text-xs">
            {t("cardGit.branchVsBase", { branch: status.branch, base: status.base })}
          </p>
          <p className="shrink-0 font-mono text-xs">
            <span className="text-status-emerald">
              {t("board.card.additions", { count: status.additions })}
            </span>{" "}
            <span className="text-status-rose">
              {t("board.card.deletions", { count: status.deletions })}
            </span>
          </p>
        </div>
        {status.pullRequest ? (
          <div className="px-3">
            <Badge variant="outline" data-testid="card-git-pr-chip">
              {t(`cardGit.checks.${status.pullRequest.checks}`)}
            </Badge>
          </div>
        ) : null}
        <div className="flex gap-2 px-3">
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                type="button"
                size="sm"
                variant="outline"
                className="flex-1"
                disabled={busy}
                data-testid="card-git-sync"
              >
                <RefreshCw aria-hidden />
                {t("cardGit.syncRebase")}
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="start">
              <DropdownMenuItem onClick={() => void sync.mutateAsync()}>
                {t("cardGit.sync")}
              </DropdownMenuItem>
              <DropdownMenuItem onClick={() => void pull.mutateAsync()}>
                {t("cardGit.rebase")}
              </DropdownMenuItem>
              <DropdownMenuItem onClick={() => void fetchRemote.mutateAsync()}>
                {t("cardGit.fetch")}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
          <Button
            type="button"
            size="sm"
            variant="outline"
            className="border-destructive text-destructive hover:bg-destructive/10"
            disabled={busy || unstaged.length === 0}
            onClick={() => setDiscardPath(null)}
          >
            <RotateCcw aria-hidden />
            {t("cardGit.discard")}
          </Button>
        </div>
      </Card>

      <Card className={panelCard}>
        <div className="flex items-center justify-between px-3">
          <h3 className="text-[11px] font-semibold tracking-wide text-text-secondary uppercase">
            {t("cardGit.staged", { count: staged.length })}
          </h3>
          <Button
            type="button"
            size="xs"
            variant="link"
            disabled={staged.length === 0}
            data-testid="card-git-unstage-all"
            onClick={() => void unstage.mutateAsync([])}
          >
            {t("cardGit.unstageAll")}
          </Button>
        </div>
        <ul>
          {staged.map((file) => (
            <CardGitFileRow
              key={`staged-${file.path}`}
              file={file}
              selected={selectedPath === file.path}
              onSelect={() => onSelectPath(file.path)}
              onToggle={() => void unstage.mutateAsync([file.path])}
            />
          ))}
        </ul>
        <div className="flex items-center justify-between px-3">
          <h3 className="text-[11px] font-semibold tracking-wide text-text-secondary uppercase">
            {t("cardGit.unstaged", { count: unstaged.length })}
          </h3>
          <Button
            type="button"
            size="xs"
            variant="link"
            disabled={unstaged.length === 0}
            data-testid="card-git-stage-all"
            onClick={() => void stage.mutateAsync([])}
          >
            {t("cardGit.stageAll")}
          </Button>
        </div>
        <ul>
          {unstaged.map((file) => (
            <CardGitFileRow
              key={`unstaged-${file.path}`}
              file={file}
              selected={selectedPath === file.path}
              onSelect={() => onSelectPath(file.path)}
              onToggle={() => void stage.mutateAsync([file.path])}
              onDiscard={() => setDiscardPath(file.path)}
            />
          ))}
        </ul>
      </Card>

      <Card className={`${panelCard} px-3`}>
        <div className="flex items-center justify-between">
          <h3 className="text-[11px] font-semibold tracking-wide text-text-secondary uppercase">
            {t("cardGit.commit")}
          </h3>
          <Button
            type="button"
            size="xs"
            variant="ghost"
            data-testid="card-git-generate-message"
            onClick={() =>
              void generate.mutateAsync().then((text) => {
                setMessage(text);
              })
            }
          >
            <Sparkles aria-hidden />
            <span className="uppercase">{t("cardGit.generateMessage")}</span>
          </Button>
        </div>
        <Textarea
          value={message}
          onChange={(event) => setMessage(event.target.value)}
          placeholder={t("cardGit.commitPlaceholder")}
          aria-label={t("cardGit.commitPlaceholder")}
          data-testid="card-git-commit-message"
        />
        <div className="flex gap-2">
          <Button
            type="button"
            size="sm"
            variant="outline"
            className="flex-[1.4]"
            disabled={!message.trim() || staged.length === 0}
            data-testid="card-git-commit"
            onClick={() => void runCommit()}
          >
            <GitCommitHorizontal aria-hidden />
            {t("cardGit.commitCount", { count: staged.length })}
          </Button>
          <DropdownMenu>
            <DropdownMenuTrigger asChild>
              <Button
                type="button"
                size="sm"
                variant="outline"
                className="flex-1"
                data-testid="card-git-push"
              >
                <Upload aria-hidden />
                {t("cardGit.pushCount", { count: status.ahead })}
              </Button>
            </DropdownMenuTrigger>
            <DropdownMenuContent align="end">
              <DropdownMenuItem
                onClick={() => void push.mutateAsync({ force: false, confirmForce: false })}
              >
                {t("cardGit.push")}
              </DropdownMenuItem>
              <DropdownMenuItem
                onClick={() =>
                  void commitAndPush.mutateAsync(message.trim()).then(() => setMessage(""))
                }
              >
                {t("cardGit.commitAndPush")}
              </DropdownMenuItem>
              <DropdownMenuItem
                onClick={() =>
                  void amend.mutateAsync(message.trim() || status.commits[0]?.subject || "")
                }
              >
                {t("cardGit.amend")}
              </DropdownMenuItem>
              <DropdownMenuItem onClick={() => setForceOpen(true)}>
                {t("cardGit.force")}
              </DropdownMenuItem>
            </DropdownMenuContent>
          </DropdownMenu>
        </div>
      </Card>

      <Card className={`${panelCard} px-3`}>
        <div className="flex items-center justify-between">
          <h3 className="text-[11px] font-semibold tracking-wide text-text-secondary uppercase">
            {t("cardGit.pullRequest")}
          </h3>
          <Button
            type="button"
            size="xs"
            variant="ghost"
            onClick={() =>
              void generate.mutateAsync().then((text) => {
                setPrTitle(`${status.humanId}: ${cardTitle}`);
                setPrBody(text);
              })
            }
          >
            <Sparkles aria-hidden />
            <span className="uppercase">{t("cardGit.generate")}</span>
          </Button>
        </div>
        {status.pullRequest ? (
          <a
            href={status.pullRequest.url}
            className="block text-sm text-accent-brand-bright hover:underline"
            data-testid="card-git-pr-link"
          >
            {status.pullRequest.title}
          </a>
        ) : (
          <>
            <Input
              value={prTitle}
              onChange={(event) => setPrTitle(event.target.value)}
              aria-label={t("cardGit.prTitleLabel")}
              data-testid="card-git-pr-title"
            />
            <Textarea
              value={prBody}
              onChange={(event) => setPrBody(event.target.value)}
              aria-label={t("cardGit.prBodyLabel")}
              data-testid="card-git-pr-body"
            />
          </>
        )}
        <div className="flex items-center justify-between text-xs">
          <span>{t("cardGit.base", { branch: status.base })}</span>
          <button
            type="button"
            className="text-text-secondary"
            aria-pressed={draft}
            onClick={() => setDraft((own) => !own)}
          >
            {t("cardGit.draft", { state: draft ? t("cardGit.on") : t("cardGit.off") })}
          </button>
        </div>
        <div className="flex gap-2">
          <Button
            type="button"
            size="sm"
            className="flex-1"
            data-testid="card-git-create-pr"
            disabled={openPr.isPending}
            onClick={() =>
              void openPr.mutateAsync({
                title: prTitle.trim() || t("cardGit.prTitle", { id: status.humanId }),
                description: prBody.trim(),
                draft,
              })
            }
          >
            <GitBranch aria-hidden />
            {t("cardGit.pushAndCreatePr")}
          </Button>
          <Button type="button" size="sm" variant="outline" disabled>
            {t("cardGit.merge")}
          </Button>
        </div>
      </Card>

      <Card className={`${panelCard} px-3`}>
        <h3 className="text-[11px] font-semibold tracking-wide text-text-secondary uppercase">
          {t("cardGit.committed", { count: status.commits.length })}
        </h3>
        <ul className="space-y-2">
          {status.commits.map((commitRow) => (
            <li key={commitRow.sha} className="flex items-start justify-between gap-2 text-xs">
              <p className="min-w-0 truncate">{commitRow.subject}</p>
              <p className="shrink-0 font-mono text-text-secondary">{commitRow.sha.slice(0, 7)}</p>
            </li>
          ))}
        </ul>
      </Card>

      {commit.isError || push.isError || sync.isError || discard.isError ? (
        <p className="px-1 py-1 text-xs text-destructive" role="alert">
          {errorText(commit.error ?? push.error ?? sync.error ?? discard.error)}
        </p>
      ) : null}

      <CardGitDiscardDialog
        open={discardPath !== undefined}
        path={discardPath ?? null}
        pending={discard.isPending}
        onCancel={() => setDiscardPath(undefined)}
        onConfirm={() => {
          void discard
            .mutateAsync({
              paths: discardPath ? [discardPath] : [],
              confirm: true,
            })
            .then(() => setDiscardPath(undefined));
        }}
      />
      <CardGitForcePushDialog
        open={forceOpen}
        pending={push.isPending}
        onCancel={() => setForceOpen(false)}
        onConfirm={() => {
          void push
            .mutateAsync({ force: true, confirmForce: true })
            .then(() => setForceOpen(false));
        }}
      />
    </aside>
  );
}
