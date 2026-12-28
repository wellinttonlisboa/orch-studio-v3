import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, expect, it, vi } from "vitest";
import "@/i18n";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import type { NewProjectDefaults } from "@/domain/project/newProjectDefaults";
import type { ProjectAnalysis } from "@/domain/project/projectAnalysis";
import { CloneRepositoryDialog } from "@/presentation/features/projects/add/CloneRepositoryDialog";
import { OpenFolderDialog } from "@/presentation/features/projects/add/OpenFolderDialog";
import { PrepareFolderDialog } from "@/presentation/features/projects/add/PrepareFolderDialog";
import { useUiStore } from "@/stores/uiStore";

const folder: ProjectAnalysis = {
  rootPath: "/code/shop",
  directoryExists: true,
  isGitRepo: true,
  gitBranch: "main",
  hasProjectFolder: false,
  hasAgentsMd: true,
  detectedStacks: [{ id: "ts", label: "TypeScript", markerFile: "tsconfig.json" }],
  detectedAgentsCount: 0,
  localBranches: [],
  remoteBranches: [],
};
let analysis: ProjectAnalysis;
let defaults: NewProjectDefaults;
const project = {
  kind: "electron",
  pickProjectDirectory: vi.fn(async () => "/code/shop"),
  analyzeProject: vi.fn(async () => analysis),
  getNewProjectDefaults: async () => defaults,
  registerProject: vi.fn(async () => ({ id: "shop" })),
  initializeProject: vi.fn(async () => ({ project: { id: "shop" } })),
  cloneGitHubProject: vi.fn(async () => ({ project: { id: "shop" } })),
};
vi.mock("@/application/gateways", () => ({ useGateways: () => ({ project }) }));

const onClose = vi.fn();
function show(dialog: ReactNode) {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(<QueryClientProvider client={client}>{dialog}</QueryClientProvider>);
}
const write = (id: string, value: string) =>
  fireEvent.change(screen.getByTestId(id), { target: { value } });
const submit = () => screen.getByTestId("add-project-submit");
const facts = async () => (await screen.findByTestId("add-project-facts")).textContent;

beforeEach(() => {
  vi.clearAllMocks();
  useUiStore.setState({ activeProjectId: null });
  analysis = folder;
  defaults = { prepareAfterClone: true, createRepository: true };
});

it("opens a folder with its own name, after saying what it is", async () => {
  show(<OpenFolderDialog open onClose={onClose} />);
  expect(submit()).toBeDisabled();
  fireEvent.click(screen.getByRole("button", { name: "Choose" }));
  expect(await facts()).toContain("branch mainWithout the files of Code Studio yetTypeScript");
  expect(screen.getByTestId("add-project-name")).toHaveValue("shop");
  screen.getByText("· you can change it");
  fireEvent.click(submit());
  await waitFor(() => expect(onClose).toHaveBeenCalled());
  // The name of the folder is not a choice.
  expect(project.registerProject).toHaveBeenCalledWith("/code/shop", undefined);
  expect(useUiStore.getState().activeProjectId).toBe("shop");
});

it("says in the field that the folder does not exist, or was refused", async () => {
  analysis = { ...folder, directoryExists: false };
  show(<OpenFolderDialog open onClose={onClose} />);
  write("add-project-folder", "/nowhere");
  await screen.findByText("This folder does not exist.");
  expect(screen.getByTestId("add-project-folder")).toBeInvalid();
  expect(submit()).toBeDisabled();
  analysis = folder;
  project.registerProject.mockRejectedValueOnce(
    new HttpRequestError("refused", 422, { code: "project.id_taken", subject: "shop" }),
  );
  write("add-project-folder", "/code/shop");
  await waitFor(() => expect(submit()).toBeEnabled());
  write("add-project-name", "My shop");
  fireEvent.click(submit());
  await screen.findByText("There is already a project with the id shop.");
  expect(project.registerProject).toHaveBeenCalledWith("/code/shop", "My shop");
  expect(onClose).not.toHaveBeenCalled();
});

it("says what preparing creates, as in the settings", async () => {
  analysis = { ...folder, isGitRepo: false, gitBranch: undefined };
  defaults = { ...defaults, createRepository: false };
  show(<PrepareFolderDialog open onClose={onClose} />);
  write("add-project-folder", "/code/shop");
  const told = await facts();
  expect(told).toContain("What will be createdNo Git repository, as in the settings");
  expect(told).toContain("Folder .code, with the board and the rules");
  expect(told).toContain("AGENTS.md already exists and stays as it is");
  fireEvent.click(submit());
  await waitFor(() => expect(onClose).toHaveBeenCalled());
  expect(project.initializeProject).toHaveBeenCalledWith("/code/shop", undefined);
});

it("clones into a folder of its own, and tells each problem where it is solved", async () => {
  show(<CloneRepositoryDialog open onClose={onClose} />);
  write("add-project-repository", "acme/shop");
  write("add-project-folder", "/code");
  expect(await facts()).toContain("It goes to /code/shop");
  await screen.findByText("Then prepares the project, as in the settings");
  for (const [code, field] of [
    ["project.repository_out_of_reach", "add-project-repository"],
    ["project.folder_taken", "add-project-folder"],
  ] as const) {
    project.cloneGitHubProject.mockRejectedValueOnce(
      new HttpRequestError("refused", 422, { code, subject: "acme/shop" }),
    );
    fireEvent.click(submit());
    await waitFor(() => expect(screen.getByTestId(field)).toBeInvalid());
    write("add-project-repository", "acme/shop ");
    write("add-project-repository", "acme/shop");
    await waitFor(() => expect(screen.getByTestId(field)).toBeValid());
  }
  fireEvent.click(submit());
  await waitFor(() => expect(onClose).toHaveBeenCalled());
  expect(project.cloneGitHubProject).toHaveBeenLastCalledWith({
    repo: "acme/shop",
    parentDir: "/code",
    displayName: undefined,
  });
});
