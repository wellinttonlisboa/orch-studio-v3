import { toast } from "sonner";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";

const refusal = new HttpRequestError("raw", 409, {
  code: "mcp.secret_unavailable",
  subject: "Jira",
});

async function fail(meta?: Record<string, unknown>) {
  const mutation = createQueryClient()
    .getMutationCache()
    .build(createQueryClient(), { mutationFn: () => Promise.reject(refusal), meta });
  await expect(mutation.execute(undefined)).rejects.toBe(refusal);
}

describe("createQueryClient", () => {
  afterEach(() => vi.restoreAllMocks());

  it("announces a refused run with the name of what is missing", async () => {
    const announced = vi.spyOn(toast, "error").mockReturnValue(1);
    await fail({ announceFailure: true });
    expect(announced).toHaveBeenCalledWith(expect.stringContaining("Jira"));
    expect(announced).not.toHaveBeenCalledWith(expect.stringContaining("raw"));
  });

  it("stays quiet for mutations that show their own errors", async () => {
    const announced = vi.spyOn(toast, "error").mockReturnValue(1);
    await fail();
    expect(announced).not.toHaveBeenCalled();
  });
});
