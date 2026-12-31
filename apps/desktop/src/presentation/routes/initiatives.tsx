import { createFileRoute, Navigate, Outlet, useRouterState } from "@tanstack/react-router";

export const Route = createFileRoute("/initiatives")({
  component: InitiativesLayout,
});

function InitiativesLayout() {
  const pathname = useRouterState({ select: (state) => state.location.pathname });
  if (pathname === "/initiatives" || pathname === "/initiatives/") {
    return <Navigate to="/mission-control" replace />;
  }
  return <Outlet />;
}
