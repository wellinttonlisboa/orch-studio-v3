import { createFileRoute, Outlet, useRouterState } from "@tanstack/react-router";
import { InitiativesPage } from "@/presentation/features/initiative/InitiativesPage";

export const Route = createFileRoute("/initiatives")({
  component: InitiativesLayout,
});

function InitiativesLayout() {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  if (pathname === "/initiatives" || pathname === "/initiatives/") {
    return <InitiativesPage />;
  }
  return <Outlet />;
}
