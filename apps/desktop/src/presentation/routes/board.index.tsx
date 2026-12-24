import { createFileRoute } from "@tanstack/react-router";
import { BoardKanban } from "@/presentation/components/BoardKanban";

export const Route = createFileRoute("/board/")({
  component: BoardIndexPage,
});

function BoardIndexPage() {
  return <BoardKanban />;
}
