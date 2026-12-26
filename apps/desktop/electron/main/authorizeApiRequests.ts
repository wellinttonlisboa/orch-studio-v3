import type { Session } from "electron";
import { isRendererPage, rendererOrigin } from "./rendererOrigin.js";

export type ApiAccess = {
  apiBaseUrl: string;
  sessionToken: string;
  rendererUrl: string;
};

/**
 * Identifies the app's own page to the sidecar. The page never sees the token, event streams
 * (which cannot set headers) are covered, and any other page in the session gets nothing.
 */
export function authorizeApiRequests(session: Session, access: ApiAccess): void {
  const { apiBaseUrl, sessionToken, rendererUrl } = access;
  session.webRequest.onBeforeSendHeaders({ urls: [`${apiBaseUrl}/*`] }, (details, callback) => {
    if (!isRendererPage(rendererUrl, details.frame?.url ?? "")) {
      callback({});
      return;
    }
    callback({
      requestHeaders: {
        ...details.requestHeaders,
        // Chromium omits Origin on requests made by pages loaded from a file.
        Origin: rendererOrigin(rendererUrl),
        Authorization: `Bearer ${sessionToken}`,
      },
    });
  });
}
