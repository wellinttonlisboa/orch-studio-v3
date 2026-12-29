import { createFileRoute } from "@tanstack/react-router";
import { BoardKanban } from "@/presentation/components/BoardKanban";

type BoardIndexSearch = {
  focus?: "you";
};

export const Route = createFileRoute("/board/")({
  validateSearch: (search: Record<string, unknown>): BoardIndexSearch => ({
    focus: search.focus === "you" ? "you" : undefined,
  }),
  component: BoardIndexPage,
});

function BoardIndexPage() {
  return <BoardKanban />;
}
