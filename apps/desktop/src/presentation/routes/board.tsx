import { createFileRoute, Outlet } from "@tanstack/react-router";

export const Route = createFileRoute("/board")({
  component: BoardLayout,
});

function BoardLayout() {
  return (
    <section className="mx-auto max-w-7xl">
      <Outlet />
    </section>
  );
}
