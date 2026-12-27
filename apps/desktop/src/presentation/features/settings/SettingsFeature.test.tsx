import { QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import type { GitChoices } from "@/domain/project/gitSettings";
import type { AttentionSettings } from "@/domain/settings/attentionSettings";
import { Toaster } from "@/presentation/components/ui/sonner";
import {
  SettingsFeature,
  type SettingsPlace,
} from "@/presentation/features/settings/SettingsFeature";
import "@/i18n";
import type { ProjectAction, ProjectActionDraft } from "@/domain/projectAction/projectAction";

type LinkProps = { children: ReactNode; search: SettingsPlace; onClick?: () => void };
vi.mock("@tanstack/react-router", () => ({
  Link: ({ children, search, onClick, ...props }: LinkProps) => (
    <a
      href={`/settings?${typeof search === "object" ? new URLSearchParams(JSON.parse(JSON.stringify(search))) : ""}`}
      onClick={onClick}
      {...props}
    >
      {children}
    </a>
  ),
  useNavigate: () => vi.fn(),
}));

const none: GitChoices = { remote: null, baseBranch: null, branchPrefix: null, branchNaming: null };
let own: GitChoices;
let attention: AttentionSettings;
let prepared: boolean;
let hooks: object[];
const attachedFiles = { readIcon: vi.fn() };
const project = {
  kind: "test",
  listProjects: async () => [
    { id: "p", displayName: "demo", path: "/demo", icon: null, archivedAtUnixMs: null },
  ],
  customizeProject: vi.fn(),
  listProjectsHub: async () => [
    {
      id: "p",
      git: { localBranches: ["main"], remoteBranches: [] },
      layout: { initialized: prepared },
    },
  ],
  getGitSettings: vi.fn(async (id: string | null) => ({
    own: id ? own : none,
    inEffect: id ? { ...none, remote: "origin", baseBranch: "main", ...clean(own) } : null,
    exampleBranch: id ? "feat/cs-1" : null,
  })),
  saveGitSettings: vi.fn(async (_id: string | null, next: GitChoices) => {
    own = next;
  }),
  trustCommand: vi.fn(async () => undefined),
  initializeProject: vi.fn(async () => undefined),
};
const clean = (all: GitChoices) =>
  Object.fromEntries(Object.entries(all).filter(([, value]) => value !== null));
let actions: ProjectAction[] = [];
const projectAction = {
  list: async () => actions,
  save: vi.fn(async (_: string, action: ProjectActionDraft) => {
    actions = [...actions, { ...action, trusted: true }];
  }),
  remove: vi.fn(async (_: string, id: string) => {
    actions = actions.filter((action) => action.id !== id);
  }),
};
const gateways = {
  projectAction,
  project,
  attachedFiles,
  settings: {
    kind: "test",
    listProjectOverrides: async () => [
      {
        projectId: "p",
        name: "demo",
        settings: own.remote ? ["git.remote"] : [],
        commandsToConfirm: 0,
      },
    ],
  },
  attentionSettings: {
    kind: "test",
    getAttentionSettings: async () => attention,
    updateAttentionSettings: vi.fn(async (next: AttentionSettings) => {
      attention = next;
      return next;
    }),
  },
  stageHooks: { kind: "test", listStageHooks: async () => hooks },
};
vi.mock("@/application/gateways", () => ({ useGateways: () => gateways }));

function show(place: SettingsPlace) {
  render(
    <QueryClientProvider client={createQueryClient()}>
      <SettingsFeature place={place} />
      <Toaster />
    </QueryClientProvider>,
  );
}

beforeEach(() => {
  vi.clearAllMocks();
  own = none;
  prepared = true;
  hooks = [];
  actions = [];
  attention = {
    notifyOnNeedsYou: true,
    notifyOnGateFailure: false,
    notifyOnAutomationFailure: true,
    projects: {},
    shortcutBindings: {},
  };
});

describe("ProjectSettings", () => {
  it("keeps the name and the icon of the project", async () => {
    project.customizeProject.mockResolvedValue({});
    show({ section: "project" });
    const name = await screen.findByRole("textbox", { name: "Name" });
    fireEvent.change(name, { target: { value: " " } });
    fireEvent.blur(name);
    expect(name).toHaveValue("demo");
    fireEvent.change(name, { target: { value: "Portal" } });
    fireEvent.blur(name);
    await waitFor(() => expect(project.customizeProject).toHaveBeenCalledWith("p", "Portal", null));
    fireEvent.click(screen.getByRole("button", { name: "Pink" }));
    const icon = { type: "initials", text: expect.any(String), color: "pink" };
    await waitFor(() =>
      expect(project.customizeProject).toHaveBeenLastCalledWith("p", expect.any(String), icon),
    );
  });

  it("only takes a picture that it can read", async () => {
    attachedFiles.readIcon.mockResolvedValue(null);
    show({ section: "project" });
    fireEvent.click(await screen.findByRole("button", { name: "Image" }));
    fireEvent.change(screen.getByTestId("project-icon-file"), {
      target: { files: [new File(["x"], "a.svg")] },
    });
    expect(await screen.findByRole("alert")).toHaveTextContent("Use a PNG");
    expect(project.customizeProject).not.toHaveBeenCalled();
  });
});

describe("SettingsFeature", () => {
  it("saves a choice of the project at once, and goes back to general with a way to undo", async () => {
    show({ section: "git" });
    const row = await screen.findByTestId("setting-git.remote");
    const field = within(row).getByRole("textbox");
    await waitFor(() => expect(field).toHaveValue("origin"));
    expect(within(row).getByText("from general")).toBeInTheDocument();

    fireEvent.change(field, { target: { value: "fork" } });
    fireEvent.blur(field);
    await waitFor(() =>
      expect(project.saveGitSettings).toHaveBeenCalledWith("p", { ...none, remote: "fork" }),
    );
    const back = await within(row).findByRole("button", { name: /Back to general/ });
    expect(await screen.findByText("1 choice of this project")).toBeInTheDocument();

    fireEvent.click(back);
    fireEvent.click(await screen.findByRole("button", { name: "Undo" }));
    await waitFor(() => expect(own.remote).toBe("fork"));
    expect(project.saveGitSettings).toHaveBeenNthCalledWith(2, "p", none);
  });

  it("tells in general which projects use another, and does not show what is of the project", async () => {
    own = { ...none, remote: "fork" };
    show({ scope: "general", section: "git" });
    const row = await screen.findByTestId("setting-git.remote");
    fireEvent.click(await within(row).findByRole("button", { name: "1 project uses another" }));
    expect(await screen.findByRole("link", { name: "demo" })).toBeInTheDocument();
    expect(screen.queryByTestId("settings-nav-verifications")).toBeNull();
    expect(screen.getByTestId("settings-nav-appearance")).toBeInTheDocument();
  });

  it("changes a notice only in the project", async () => {
    show({ section: "notices" });
    const notice = await screen.findByRole("switch", { name: "A verification stopped a card" });
    await waitFor(() => expect(notice).toBeEnabled());
    expect(notice).not.toBeChecked();
    fireEvent.click(notice);
    await waitFor(() => expect(attention.projects.p?.gateFailure).toBe(true));
    expect(attention.notifyOnGateFailure).toBe(false);
  });

  it("finds a setting in the project and in general", async () => {
    show({ section: "git" });
    await screen.findByTestId("settings-scope");
    fireEvent.change(screen.getByTestId("settings-search"), { target: { value: "base bra" } });
    const found = within(screen.getByTestId("settings-search-results")).getAllByRole("link");
    expect(found.map((link) => link.getAttribute("href"))).toEqual([
      "/settings?scope=project&section=git&setting=git.base_branch",
      "/settings?scope=general&section=git&setting=git.base_branch",
    ]);
  });

  it("offers to prepare a project that has no place for the choices of the team", async () => {
    prepared = false;
    show({ section: "git" });
    fireEvent.click(await screen.findByRole("button", { name: "Prepare project" }));
    await waitFor(() => expect(project.initializeProject).toHaveBeenCalled());
    expect(screen.getByTestId("settings-git-remote")).toBeDisabled();
  });

  it("shows the whole command of the repository before a person lets it run", async () => {
    hooks = [
      {
        id: "h",
        projectId: "p",
        stage: "implement",
        timing: "pre_stage",
        name: "Install",
        command: "pnpm install --frozen-lockfile",
        timeoutSecs: 60,
        failClosed: true,
        enabled: true,
        confirmed: false,
      },
    ];
    show({ section: "stageHooks" });
    expect(await screen.findByText("pnpm install --frozen-lockfile")).toBeInTheDocument();
    expect(screen.queryByRole("switch")).toBeNull();
    fireEvent.click(screen.getByRole("button", { name: "Let it run" }));
    await waitFor(() =>
      expect(project.trustCommand).toHaveBeenCalledWith("p", "pnpm install --frozen-lockfile"),
    );
  });

  it("removes an action and brings it back", async () => {
    actions = [
      {
        id: "dev",
        owner: "person",
        name: "Server",
        command: "pnpm dev",
        icon: "globe",
        shortcut: 1,
        main: false,
        onNewCopy: true,
        trusted: true,
      },
    ];
    show({ section: "project" });
    const row = await screen.findByTestId("project-action-dev");
    for (const text of ["pnpm dev", "main", "when a copy is created", "only mine", "Alt+1"]) {
      expect(within(row).getByText(text)).toBeInTheDocument();
    }
    fireEvent.click(within(row).getByRole("button", { name: "Delete Server" }));
    const told = (await screen.findByText("Server was deleted.")).closest("li") as HTMLElement;
    fireEvent.click(within(told).getByRole("button", { name: "Undo" }));
    await waitFor(() => expect(projectAction.save).toHaveBeenCalled());
    expect(await screen.findByTestId("project-action-dev")).toBeInTheDocument();
  });
});
