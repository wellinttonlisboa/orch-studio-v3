import { createFileRoute, Outlet } from "@tanstack/react-router";

export const Route = createFileRoute("/board")({
  component: BoardLayout,
});

function BoardLayout() {
  return (
    <section className="mx-auto w-full max-w-7xl has-[[data-workbench]]:h-full has-[[data-workbench]]:max-w-none">
      <Outlet />
    </section>
  );
}
