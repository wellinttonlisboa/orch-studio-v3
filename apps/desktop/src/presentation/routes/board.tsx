import { createFileRoute } from "@tanstack/react-router";
import { BoardKanban } from "@/presentation/components/BoardKanban";

export const Route = createFileRoute("/board")({
  component: BoardPage,
});

function BoardPage() {
  return (
    <section className="mx-auto max-w-7xl">
      <BoardKanban />
    </section>
  );
}
