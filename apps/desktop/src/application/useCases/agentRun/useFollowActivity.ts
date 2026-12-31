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
    return agentRun.subscribeActivityChanges?.((kind) => {
      void client.invalidateQueries({ queryKey: ["agent-run", "working"] });
      if (kind === "queue_changed") {
        void client.invalidateQueries({ queryKey: ["request-queue"] });
      }
      if (
        kind === "needs_you" ||
        kind === "run_finished" ||
        kind === "run_started" ||
        kind === "worktree_changed" ||
        kind === "card_git_status_changed" ||
        kind === "card_git_commit_created" ||
        kind === "card_git_pushed" ||
        kind === "card_git_pr_opened"
      ) {
        void refreshQueries(client, ["boardProjection"]);
        void client.invalidateQueries({ queryKey: ["flow"] });
        void client.invalidateQueries({ queryKey: ["project-attention"] });
        void refreshQueries(client, ["worktree"]);
        void refreshQueries(client, ["card-git"]);
      }
      if (
        kind === "initiative_changed" ||
        kind === "run_finished" ||
        kind === "run_started" ||
        kind === "needs_you"
      ) {
        void client.invalidateQueries({ queryKey: ["initiatives"] });
      }
    });
  }, [agentRun, client, enabled]);
}
