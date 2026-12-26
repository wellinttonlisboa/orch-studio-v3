import { toast } from "sonner";
import { afterEach, describe, expect, it, vi } from "vitest";
import { createQueryClient } from "@/app/queryClient";
import { HttpRequestError } from "@/application/errors/httpRequestError";
import i18n from "@/i18n";

const refusal = new HttpRequestError("raw", 409, {
  code: "mcp.secret_unavailable",
  subject: "Jira",
});

async function fail(meta?: Record<string, unknown>, error = refusal) {
  const mutation = createQueryClient()
    .getMutationCache()
    .build(createQueryClient(), { mutationFn: () => Promise.reject(error), meta });
  await expect(mutation.execute(undefined)).rejects.toBe(error);
}

describe("createQueryClient", () => {
  afterEach(() => vi.restoreAllMocks());

  it("announces a refused run with the name of what is missing", async () => {
    const announced = vi.spyOn(toast, "error").mockReturnValue(1);
    await fail({ announceFailure: true });
    expect(announced).toHaveBeenCalledWith(expect.stringContaining("Jira"));
    expect(announced).not.toHaveBeenCalledWith(expect.stringContaining("raw"));
  });

  it("uses the message of the action when the failure has none", async () => {
    const announced = vi.spyOn(toast, "error").mockReturnValue(1);
    await fail({ announceFailure: "vault.toast.error" }, new HttpRequestError("raw", 400, null));
    expect(announced).toHaveBeenCalledWith(i18n.t("vault.toast.error"));
  });

  it("stays quiet for mutations that show their own errors", async () => {
    const announced = vi.spyOn(toast, "error").mockReturnValue(1);
    await fail();
    expect(announced).not.toHaveBeenCalled();
  });
});
