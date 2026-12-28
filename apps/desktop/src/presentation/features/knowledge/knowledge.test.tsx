import { QueryClient, QueryClientProvider } from "@tanstack/react-query";
import { fireEvent, render, screen, waitFor, within } from "@testing-library/react";
import type { ReactNode } from "react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import "@/i18n";
import type { KnownPiece } from "@/domain/knowledge/knownPiece";
import type { Memory, MemoryDraft } from "@/domain/knowledge/memory";
import type { MemoryProposal } from "@/domain/knowledge/memoryProposal";
import type { MemoryChoices, MemorySettings } from "@/domain/knowledge/memorySettings";
import type { SubjectReading } from "@/domain/knowledge/subjectReading";
import type { UnansweredSearch } from "@/domain/knowledge/unansweredSearch";
import { Toaster } from "@/presentation/components/ui/sonner";
import { KnowledgeFeature } from "@/presentation/features/knowledge/KnowledgeFeature";

vi.mock("@tanstack/react-router", () => ({
  useNavigate: () => vi.fn(),
  Link: ({ children }: { children: ReactNode }) => <a href="/">{children}</a>,
}));

const refund: Memory = {
  id: "refund",
  owner: "team",
  kind: "caution",
  text: "The refund only works until 90 days.",
  createdAtUnixMs: 1,
  updatedAtUnixMs: 1,
  times: 2,
  origin: null,
  uses: [{ ownerKind: "conversation", ownerId: "s", title: "Partial refund", lastAtUnixMs: 1 }],
};
const found: KnownPiece[] = [
  { source: "document", place: "docs/pay.md", heading: "Refunds", kind: null, text: "90 days" },
  { source: "memory", place: "refund", heading: "", kind: "caution", text: refund.text },
];
const learned = (own: Partial<MemoryProposal>): MemoryProposal => ({
  id: "a",
  kind: "fact",
  text: "The invoice closes on day 25.",
  origin: { ownerKind: "card", ownerId: "c", title: "Coupons" },
  replaces: null,
  createdAtUnixMs: 1,
  ...own,
});
const untouched: MemorySettings = {
  own: { remember: null, learn: null, subjects: null, subjectsCli: null },
  remembers: true,
  learns: "ask",
  readsSubjects: "nobody",
  subjectsCli: null,
};
const nobody: SubjectReading = {
  reader: "nobody",
  read: 0,
  parts: 0,
  trouble: null,
  model: { state: "missing", doneBytes: 0, bytes: 1000, failure: null },
  keys: [],
};
let unanswered: UnansweredSearch[] = [];
let settings = untouched;
let reading = nobody;
const talks = { getConversationDefaults: async () => ({ inEffect: {} }) };
const agent = {
  subscribeAgentsChanged: () => () => undefined,
  detectInstalledAgents: async () => ({
    agents: [
      { kind: "claude_code", displayName: "Claude Code", installed: true },
      { kind: "codex_cli", displayName: "Codex", installed: false },
    ],
  }),
};
const vault = { upsertSecret: vi.fn(async () => undefined) };
let proposals: MemoryProposal[] = [];
let memories: Memory[] = [];
let paths: string[] = [];
let activeProjectId: string | null = "p";
const documents = () => ({
  sources: paths.map((path) => ({ path, documents: 3, waiting: 0, unread: [] })),
  suggestions: ["docs", "README.md"].filter((own) => !paths.includes(own)),
});
const knowledge = {
  kind: "test",
  listAdrs: vi.fn(async () => []),
  listRules: vi.fn(async () => []),
  listMemories: vi.fn(async () => memories),
  createMemory: vi.fn(async (_: string, own: MemoryDraft) => {
    const memory = { ...refund, ...own, id: "new", times: 0, uses: [] };
    memories = [memory, ...memories];
    return memory;
  }),
  updateMemory: vi.fn(async (_: string, id: string, own: MemoryDraft) => {
    memories = memories.map((one) => (one.id === id ? { ...one, ...own } : one));
  }),
  deleteMemory: vi.fn(async (_: string, id: string) => {
    memories = memories.filter((own) => own.id !== id);
  }),
  memorySettings: vi.fn(async () => settings),
  saveMemorySettings: vi.fn(async (_: string | null, own: MemoryChoices) => {
    settings = {
      ...settings,
      own,
      readsSubjects: own.subjects ?? "nobody",
      subjectsCli: own.subjectsCli,
    };
    reading = { ...reading, reader: settings.readsSubjects };
    return settings;
  }),
  subjectReading: vi.fn(async () => reading),
  fetchModel: vi.fn(async () => {
    reading = { ...reading, model: { ...reading.model, state: "coming", doneBytes: 250 } };
  }),
  readAgain: vi.fn(async () => undefined),
  listUnanswered: vi.fn(async () => unanswered),
  forgetUnanswered: vi.fn(async (_: string, text: string) => {
    unanswered = unanswered.filter((own) => own.text !== text);
  }),
  listProposals: vi.fn(async () => proposals),
  keepProposal: vi.fn(async (_: string, id: string) => {
    proposals = proposals.filter((own) => own.id !== id);
  }),
  discardProposal: vi.fn(async (_: string, id: string) => {
    proposals = proposals.filter((own) => own.id !== id);
  }),
  correctProposal: vi.fn(async () => undefined),
  search: vi.fn(async () => found),
  documentSources: vi.fn(async () => documents()),
  saveDocumentSources: vi.fn(async (_: string, next: string[]) => {
    paths = next;
    return documents();
  }),
};
vi.mock("@/application/gateways", () => ({
  useGateways: () => ({ knowledge, vault, settings: talks, agent }),
}));
vi.mock("@/application/useCases/useActiveProject", () => ({
  useActiveProject: () => ({ activeProjectId }),
}));

function show() {
  const client = new QueryClient({ defaultOptions: { queries: { retry: false } } });
  render(
    <QueryClientProvider client={client}>
      <KnowledgeFeature />
      <Toaster />
    </QueryClientProvider>,
  );
}

const click = (name: string | RegExp) => fireEvent.click(screen.getByRole("button", { name }));

beforeEach(() => {
  vi.clearAllMocks();
  memories = [refund];
  proposals = [];
  settings = untouched;
  unanswered = [];
  reading = nobody;
  paths = [];
  activeProjectId = "p";
});

describe("KnowledgeFeature", () => {
  it("asks for a project first", () => {
    activeProjectId = null;
    show();
    expect(screen.getByRole("heading", { name: "Knowledge" })).toBeInTheDocument();
    expect(screen.getByText("Set an active project to manage knowledge.")).toBeInTheDocument();
  });

  it("keeps what a person writes, and shows it", async () => {
    memories = [];
    show();
    fireEvent.click(await screen.findByRole("button", { name: "Write one" }));
    expect(screen.getByTestId("memory-save")).toBeDisabled();
    fireEvent.change(screen.getByTestId("memory-text"), { target: { value: " Use card 4242. " } });
    click("How to");
    click("Only me");
    fireEvent.click(screen.getByTestId("memory-save"));
    const kept = { owner: "person", kind: "how_to", text: "Use card 4242." };
    await waitFor(() => expect(knowledge.createMemory).toHaveBeenCalledWith("p", kept));
    const detail = await screen.findByTestId("memory-detail");
    expect(detail).toHaveTextContent("No agent has begun with it yet.");
  });

  it("shows where a memory was of use, and brings back one that was forgotten", async () => {
    show();
    fireEvent.click(await screen.findByTestId("memory-refund"));
    const detail = within(screen.getByTestId("memory-detail"));
    expect(detail.getByRole("link", { name: "Partial refund" })).toBeInTheDocument();
    click("Only me");
    await waitFor(() =>
      expect(knowledge.updateMemory).toHaveBeenCalledWith("p", "refund", {
        owner: "person",
        kind: "caution",
        text: refund.text,
      }),
    );
    await waitFor(() => expect(detail.getByRole("button", { name: "Forget" })).toBeEnabled());
    click("Forget");
    fireEvent.click(await screen.findByRole("button", { name: "Undo" }));
    await waitFor(() => expect(knowledge.createMemory).toHaveBeenCalled());
  });

  it("lets a person decide what agents learned", async () => {
    const replaces = { id: "refund", text: refund.text };
    proposals = [
      learned({}),
      learned({ id: "b", text: "Use card 4242." }),
      learned({ id: "c", text: "The refund works until 60 days.", replaces }),
    ];
    show();
    const row = (id: string) => within(screen.getByTestId(`proposal-${id}`));
    const list = within(await screen.findByTestId("knowledge-proposals"));
    expect(row("a").getByText("from the card “Coupons”")).toBeInTheDocument();
    expect(row("c").getByText(/It says the opposite of a memory/)).toHaveTextContent(refund.text);

    fireEvent.click(row("a").getByRole("button", { name: /^Correct/ }));
    fireEvent.change(screen.getByTestId("memory-text"), { target: { value: "Day 26." } });
    fireEvent.click(screen.getByTestId("memory-save"));
    const words = { kind: "fact", text: "Day 26." };
    await waitFor(() => expect(knowledge.correctProposal).toHaveBeenCalledWith("p", "a", words));
    await waitFor(() => expect(screen.queryByTestId("memory-form")).not.toBeInTheDocument());

    fireEvent.click(list.getByRole("button", { name: "Keep the 2" }));
    await waitFor(() => expect(proposals.map((own) => own.id)).toEqual(["c"]));
    await waitFor(() => expect(screen.queryByTestId("proposal-a")).not.toBeInTheDocument());
    fireEvent.click(row("c").getByRole("button", { name: "Keep the old one" }));
    await waitFor(() => expect(knowledge.discardProposal).toHaveBeenCalledWith("p", "c"));
  });

  it("shows only what came from cards", async () => {
    const origin = { ownerKind: "card", ownerId: "c", title: "Coupons" } as const;
    memories = [refund, { ...refund, id: "coupon", origin }];
    show();
    await screen.findByTestId("memory-coupon");
    click("From cards");
    expect(screen.queryByTestId("memory-refund")).not.toBeInTheDocument();
    fireEvent.click(screen.getByTestId("memory-coupon"));
    expect(screen.getByRole("link", { name: "Coupons" })).toBeInTheDocument();
  });

  it("finds words in everything, and goes to the memory", async () => {
    show();
    const field = screen.getByTestId("knowledge-search");
    fireEvent.change(field, { target: { value: "refund" } });
    const list = within(await screen.findByTestId("knowledge-found"));
    expect(knowledge.search).toHaveBeenCalledWith("p", "refund");
    expect(list.getByText("docs/pay.md")).toBeInTheDocument();
    fireEvent.click(list.getByRole("button", { name: /until 90 days/ }));
    expect(screen.getByTestId("memory-detail")).toBeInTheDocument();
    expect(field).toHaveValue("");
  });

  it("chooses the documents of the project", async () => {
    show();
    fireEvent.mouseDown(screen.getByTestId("knowledge-tab-documents"), { button: 0 });
    fireEvent.click(await screen.findByRole("button", { name: "Include docs" }));
    const list = within(screen.getByTestId("knowledge-documents"));
    expect(await list.findByText("3 documents")).toBeInTheDocument();
    fireEvent.change(screen.getByTestId("knowledge-document-path"), {
      target: { value: "notes" },
    });
    fireEvent.click(list.getByRole("button", { name: "Include" }));
    await waitFor(() => expect(paths).toEqual(["docs", "notes"]));
    fireEvent.click(await list.findByRole("button", { name: "Take docs out" }));
    await waitFor(() => expect(paths).toEqual(["notes"]));
  });

  it("offers first a CLI that is installed, and tells when its plan runs out", async () => {
    show();
    expect(await screen.findByTestId("subject-reader-which-cli")).toHaveTextContent("Claude Code");
    reading = { ...reading, parts: 3, trouble: "knowledge.cli_limit" };
    fireEvent.click(screen.getByTestId("subject-reader-save"));
    const trouble = await screen.findByTestId("subject-trouble");
    expect(trouble).toHaveTextContent("The plan of Claude Code ran out.");
    expect(settings.own).toMatchObject({ subjects: "cli", subjectsCli: "claude_code" });
    expect(knowledge.fetchModel).not.toHaveBeenCalled();
  });

  it("asks once how to search by subject, and brings the model", async () => {
    show();
    fireEvent.click(await screen.findByTestId("subject-reader-computer"));
    fireEvent.click(await screen.findByRole("button", { name: "Download and use" }));
    expect(await screen.findByText("Downloading the model: 250 byte of 1,000 byte")).toBeVisible();
    expect(settings.own.subjects).toBe("computer");
    expect(screen.queryByTestId("subject-reader-ask")).not.toBeInTheDocument();
  });

  it("keeps the key of a service in the vault, and says when it does not work", async () => {
    show();
    fireEvent.click(await screen.findByTestId("subject-reader-voyage"));
    expect(screen.getByTestId("subject-reader-save")).toBeDisabled();
    fireEvent.change(screen.getByTestId("subject-reader-key"), { target: { value: " k-1 " } });
    reading = { ...reading, parts: 3, trouble: "knowledge.key_refused" };
    fireEvent.click(screen.getByTestId("subject-reader-save"));
    const trouble = await screen.findByTestId("subject-trouble");
    expect(trouble).toHaveTextContent("Voyage did not accept the key.");
    const kept = expect.objectContaining({ key: "VOYAGE_API_KEY", scope: "global", value: "k-1" });
    expect(vault.upsertSecret).toHaveBeenCalledWith(kept);
    expect(knowledge.fetchModel).not.toHaveBeenCalled();
    click("Try again");
    await waitFor(() => expect(knowledge.readAgain).toHaveBeenCalled());
  });

  it("shows what agents did not find, for a person to answer", async () => {
    const origin = { ownerKind: "card" as const, ownerId: "c1", title: "Coupons" };
    unanswered = [{ text: "Which queue has the invoices?", origin, times: 3, lastAtUnixMs: 1 }];
    show();
    const list = await screen.findByTestId("knowledge-unanswered");
    expect(list).toHaveTextContent("3 times");
    fireEvent.click(screen.getByRole("button", { name: /^Answer: Which queue/ }));
    expect(screen.getByTestId("memory-form")).toHaveTextContent("Which queue has the invoices?");
    fireEvent.change(screen.getByTestId("memory-text"), { target: { value: "The one of taxes." } });
    fireEvent.click(screen.getByTestId("memory-save"));
    await waitFor(() => expect(screen.queryByTestId("knowledge-unanswered")).toBeNull());
    expect(knowledge.createMemory).toHaveBeenCalled();
  });
});
