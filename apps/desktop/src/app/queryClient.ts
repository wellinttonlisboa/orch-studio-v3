import { MutationCache, QueryClient } from "@tanstack/react-query";
import { toast } from "sonner";
import { describeRequestError } from "@/application/errors/describeRequestError";
import i18n from "@/i18n";

/** Mutations with `meta.announceFailure` tell the user, in their language, why they failed. */
export function createQueryClient(): QueryClient {
  return new QueryClient({
    defaultOptions: { queries: { staleTime: 10_000, retry: 1 } },
    mutationCache: new MutationCache({
      onError: (error, _variables, _context, mutation) => {
        if (mutation.meta?.announceFailure) {
          const { keys, values } = describeRequestError(error);
          toast.error(i18n.t(keys, values));
        }
      },
    }),
  });
}
