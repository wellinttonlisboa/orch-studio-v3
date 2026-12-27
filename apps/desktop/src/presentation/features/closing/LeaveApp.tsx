import { useNavigate } from "@tanstack/react-router";
import { Bot, Check, Clock3 } from "lucide-react";
import { useCallback, useState } from "react";
import { useTranslation } from "react-i18next";
import { type LeavingAgent, useLeaveApp } from "@/application/useCases/system/useLeaveApp";
import { Badge } from "@/presentation/components/ui/badge";
import { Button } from "@/presentation/components/ui/button";
import {
  Dialog,
  DialogContent,
  DialogDescription,
  DialogFooter,
  DialogHeader,
  DialogTitle,
} from "@/presentation/components/ui/dialog";
import { Notice } from "@/presentation/components/ui/notice";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useFormats } from "@/presentation/hooks/useFormats";
import { useUiStore } from "@/stores/uiStore";

/** Asks what to do with the agents that work when the person leaves the app. */
export function LeaveApp() {
  const { t } = useTranslation();
  const navigate = useNavigate();
  const setActiveProjectId = useUiStore((state) => state.setActiveProjectId);
  // While it waits, the person may go and answer an agent.
  const [aside, setAside] = useState(false);
  const { step, agents, leave, wait, stay } = useLeaveApp(useCallback(() => setAside(false), []));
  const left = agents.filter((agent) => !agent.ended).length;

  if (step === "none") {
    return null;
  }
  const answer = ({ projectId, run, conversationId }: LeavingAgent) => {
    setActiveProjectId(projectId);
    setAside(true);
    if (run.cardId) {
      const params = { cardId: run.cardId };
      void navigate({ to: "/board/$cardId", params, search: { tab: "live" } });
    } else if (conversationId) {
      void navigate({ to: "/sessions/$sessionId", params: { sessionId: conversationId } });
    }
  };
  if (aside && step === "waiting") {
    return (
      <div className="fixed right-4 bottom-12 z-40 max-w-md rounded-xl bg-surface-canvas shadow-lg">
        <Notice
          icon={Clock3}
          tone="next"
          role="status"
          title={t("closing.asideTitle", { count: left })}
          actions={
            <Button size="sm" variant="outline" onClick={() => setAside(false)}>
              {t("closing.show")}
            </Button>
          }
        />
      </div>
    );
  }
  const waiting = step === "waiting";
  return (
    <Dialog open onOpenChange={stay}>
      <DialogContent className="sm:max-w-xl" data-testid="leave-app">
        <DialogHeader>
          <DialogTitle>
            {waiting ? t("closing.waitingTitle") : t("closing.askTitle", { count: left })}
          </DialogTitle>
          <DialogDescription>
            {t(waiting ? "closing.waitingText" : "closing.askText")}
          </DialogDescription>
        </DialogHeader>
        <ul className="max-h-[50vh] overflow-y-auto rounded-lg border border-border-hairline bg-surface-elevated">
          {agents.map((agent) => (
            <AgentRow
              key={agent.run.id}
              agent={agent}
              onAnswer={waiting ? () => answer(agent) : undefined}
            />
          ))}
        </ul>
        <DialogFooter>
          <Button variant="ghost" onClick={stay}>
            {t(waiting ? "closing.keepUsing" : "common.cancel")}
          </Button>
          <Button variant="outline" onClick={leave}>
            {t(waiting ? "closing.leaveNow" : "closing.leave")}
          </Button>
          {waiting ? null : <Button onClick={wait}>{t("closing.wait")}</Button>}
        </DialogFooter>
      </DialogContent>
    </Dialog>
  );
}

function AgentRow({ agent, onAnswer }: { agent: LeavingAgent; onAnswer?: () => void }) {
  const { t } = useTranslation();
  const formats = useFormats();
  const cliName = useCliName();
  const { run, ended } = agent;
  const place = run.stage ? t(`cardStage.${run.stage}`) : t("closing.conversation");
  return (
    <li className="flex items-center gap-3 border-b border-border-hairline px-3.5 py-2.5 last:border-b-0">
      <Bot className="size-4 shrink-0 text-accent-brand-bright" aria-hidden />
      <div className="min-w-0 flex-1">
        <p className="truncate text-sm font-medium">{agent.title}</p>
        <p className="truncate text-[13px] text-text-muted">
          {[agent.projectName, place, cliName(run.providerSlug)].join(" · ")}
        </p>
      </div>
      {ended ? (
        <Badge variant="success">
          <Check aria-hidden />
          {t("closing.ended")}
        </Badge>
      ) : (
        <>
          <span className="text-[13px] whitespace-nowrap text-text-muted">
            {formats.duration(Date.now() - run.startedAtUnixMs)}
          </span>
          <Badge variant={run.waitsForPerson ? "warning" : "info"}>
            {t(run.waitsForPerson ? "closing.waitsForYou" : "closing.working")}
          </Badge>
          {run.waitsForPerson && onAnswer ? (
            <Button size="sm" variant="outline" onClick={onAnswer}>
              {t("closing.answer")}
            </Button>
          ) : null}
        </>
      )}
    </li>
  );
}
