import { useQueryClient } from "@tanstack/react-query";
import { useEffect } from "react";
import { useGateways } from "@/application/gateways";
import { refreshQueries } from "@/application/refreshQueries";

/** Follows the activity stream and refreshes what waits, the queue, and finished work. */
export function useFollowActivity(enabled: boolean) {
  const { agentRun } = useGateways();
  const client = useQueryClient();
  useEffect(() => {
    if (!enabled) {
      return;
    }
    let timer: ReturnType<typeof setTimeout> | null = null;
    let queue = false;
    let board = false;
    let initiatives = false;
    const flush = () => {
      timer = null;
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
      if (queue) {
        queue = false;
        void client.invalidateQueries({ queryKey: ["request-queue"] });
      }
      if (board) {
        board = false;
        void refreshQueries(client, ["boardProjection"]);
        void client.invalidateQueries({ queryKey: ["flow"] });
        void client.invalidateQueries({ queryKey: ["project-attention"] });
        void refreshQueries(client, ["worktree"]);
        void refreshQueries(client, ["card-git"]);
      }
      if (initiatives) {
        initiatives = false;
        void client.invalidateQueries({ queryKey: ["initiatives"] });
      }
    };
    const unsubscribe = agentRun.subscribeActivityChanges?.((kind) => {
      queue ||= kind === "queue_changed";
      board ||=
        kind === "needs_you" ||
        kind === "run_finished" ||
        kind === "run_started" ||
        kind === "worktree_changed" ||
        kind === "card_git_status_changed" ||
        kind === "card_git_commit_created" ||
        kind === "card_git_pushed" ||
        kind === "card_git_pr_opened";
      initiatives ||=
        kind === "initiative_changed" ||
        kind === "run_finished" ||
        kind === "run_started" ||
        kind === "needs_you";
      if (timer == null) {
        timer = setTimeout(flush, 40);
      }
    });
    return () => {
      if (timer != null) {
        clearTimeout(timer);
      }
      unsubscribe?.();
    };
  }, [agentRun, client, enabled]);
}
