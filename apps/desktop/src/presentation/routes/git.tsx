import { createFileRoute, redirect } from "@tanstack/react-router";

export const Route = createFileRoute("/git")({
  beforeLoad: () => {
    throw redirect({ to: "/changes" });
  },
});
