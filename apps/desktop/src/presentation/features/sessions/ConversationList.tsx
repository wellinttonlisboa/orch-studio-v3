import { Link } from "@tanstack/react-router";
import { Plus, Search } from "lucide-react";
import { useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { useAgentSessions } from "@/application/useCases/agentSession/useAgentSessions";
import { groupSessionsByDay } from "@/domain/agentSession/agentSession";
import { Button } from "@/presentation/components/ui/button";
import { Input } from "@/presentation/components/ui/input";
import { Pane } from "@/presentation/components/ui/pane";
import { ConversationListItem } from "@/presentation/features/sessions/ConversationListItem";
import { useCliName } from "@/presentation/hooks/useCliName";
import { useNow } from "@/presentation/hooks/useNow";

type ConversationListProps = {
  projectId: string;
  currentId: string | null;
};

/** Conversations of the project, by day, and where each one stands. */
export function ConversationList({ projectId, currentId }: ConversationListProps) {
  const { t } = useTranslation();
  const cliName = useCliName();
  const sessions = useAgentSessions(projectId);
  const [filter, setFilter] = useState("");
  const now = useNow(sessions.data?.some((own) => own.run) ?? false);
  const groups = useMemo(() => {
    const words = filter.trim().toLowerCase();
    const found = (sessions.data ?? []).filter((own) => own.title.toLowerCase().includes(words));
    return groupSessionsByDay(found, Date.now());
  }, [filter, sessions.data]);

  return (
    <aside
      aria-label={t("sessions.title")}
      className="flex w-[270px] shrink-0 flex-col border-r border-border-hairline bg-surface-docked/70"
    >
      <div className="space-y-2 border-b border-border-hairline p-3">
        <Button asChild className="w-full">
          <Link to="/sessions" data-testid="sessions-new">
            <Plus aria-hidden />
            {t("sessions.new")}
          </Link>
        </Button>
        <div className="relative">
          <Search
            className="absolute top-1/2 left-3 size-3.5 -translate-y-1/2 text-text-muted"
            aria-hidden
          />
          <Input
            type="search"
            className="h-8 pl-8"
            aria-label={t("sessions.search")}
            placeholder={t("sessions.search")}
            value={filter}
            onChange={(event) => setFilter(event.target.value)}
          />
        </div>
      </div>
      <div className="min-h-0 flex-1 overflow-y-auto" data-testid="sessions-list">
        {groups.map(({ day, sessions: own }) => (
          <Pane key={day} title={t(`sessions.day.${day}`)} aside={own.length}>
            <ul className="-mx-1.5 space-y-0.5">
              {own.map((session) => (
                <li key={session.id}>
                  <ConversationListItem
                    session={session}
                    now={now}
                    timed={day === "today"}
                    current={session.id === currentId}
                    cliName={cliName(session.providerSlug)}
                  />
                </li>
              ))}
            </ul>
          </Pane>
        ))}
        {groups.length === 0 ? (
          <p className="p-3 text-[13px] text-text-secondary">
            {t(
              sessions.isLoading
                ? "state.loading"
                : filter.trim()
                  ? "sessions.noneFound"
                  : "sessions.empty",
            )}
          </p>
        ) : null}
      </div>
    </aside>
  );
}
