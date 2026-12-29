import { useNavigate, useRouterState } from "@tanstack/react-router";
import { useEffect } from "react";
import { useProjects } from "@/application/useCases/useProjects";
import { pageNeedsProject } from "@/domain/navigation/sidebarNavConfig";

/** Goes to the overview when the page was about a project and none is left. */
export function useLeaveProjectPages() {
  const navigate = useNavigate();
  const pathname = useRouterState({ select: (s) => s.location.pathname });
  const isEmpty = useProjects().data?.length === 0;
  const leaves = isEmpty && pageNeedsProject(pathname);
  useEffect(() => {
    if (leaves) {
      void navigate({ to: "/", replace: true });
    }
  }, [leaves, navigate]);
}
