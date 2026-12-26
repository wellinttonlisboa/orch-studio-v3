import { type ChildProcess, spawn } from "node:child_process";
import { createServer } from "node:net";
import { access } from "node:fs/promises";
import path from "node:path";
import { constants as fsConstants } from "node:fs";
import { fileURLToPath } from "node:url";
import { app } from "electron";
import { createApiSessionToken } from "./apiSessionToken.js";

const HEALTH_POLL_INTERVAL_MS = 250;
const HEALTH_TIMEOUT_MS = 120_000;
const STOP_GRACE_MS = 5_000;

const moduleDir = path.dirname(fileURLToPath(import.meta.url));

function delay(ms: number, signal?: AbortSignal): Promise<void> {
  return new Promise((resolve, reject) => {
    if (signal?.aborted) {
      reject(new Error("aborted"));
      return;
    }
    const timer = setTimeout(() => {
      signal?.removeEventListener("abort", onAbort);
      resolve();
    }, ms);
    const onAbort = () => {
      clearTimeout(timer);
      reject(new Error("aborted"));
    };
    signal?.addEventListener("abort", onAbort, { once: true });
  });
}

async function fileIsExecutable(filePath: string): Promise<boolean> {
  try {
    await access(filePath, fsConstants.X_OK);
    return true;
  } catch {
    return false;
  }
}

async function resolveOrchBinaryPath(): Promise<string> {
  if (app.isPackaged) {
    const sidecarDir = path.join(process.resourcesPath, "sidecar");
    const fileName =
      process.platform === "win32"
        ? "orch-win.exe"
        : process.platform === "darwin"
          ? "orch-darwin"
          : "orch-linux";
    const binaryPath = path.join(sidecarDir, fileName);
    if (!(await fileIsExecutable(binaryPath))) {
      throw new Error(`Packaged orch sidecar not found or not executable: ${binaryPath}`);
    }
    return binaryPath;
  }

  const repoRoot = path.resolve(moduleDir, "../../../..");
  const debugName = process.platform === "win32" ? "orch.exe" : "orch";
  const candidates = [
    path.join(repoRoot, "target", "debug", debugName),
    path.join(repoRoot, "target", "release", debugName),
  ];

  for (const candidate of candidates) {
    if (await fileIsExecutable(candidate)) {
      return candidate;
    }
  }

  throw new Error(
    `Orch binary not found under ${repoRoot}/target/{{debug,release}}/${debugName}. Run: cargo build -p orch-cli`,
  );
}

function reserveEphemeralPort(): Promise<number> {
  return new Promise((resolve, reject) => {
    const server = createServer();
    server.unref();
    server.on("error", reject);
    server.listen(0, "127.0.0.1", () => {
      const address = server.address();
      if (address === null || typeof address === "string") {
        server.close(() => reject(new Error("Failed to reserve ephemeral port")));
        return;
      }
      const { port } = address;
      server.close((closeError) => {
        if (closeError) {
          reject(closeError);
          return;
        }
        resolve(port);
      });
    });
  });
}

async function waitForHealth(baseUrl: string, signal: AbortSignal): Promise<void> {
  const healthUrl = new URL("/api/health", baseUrl).toString();
  const deadline = Date.now() + HEALTH_TIMEOUT_MS;

  while (Date.now() < deadline) {
    if (signal.aborted) {
      throw new Error("Sidecar startup aborted");
    }
    try {
      const response = await fetch(healthUrl, {
        signal: AbortSignal.timeout(2_000),
      });
      if (response.ok) {
        return;
      }
    } catch {
      // Sidecar still starting
    }
    await delay(HEALTH_POLL_INTERVAL_MS, signal);
  }

  throw new Error(`Timed out waiting for sidecar health at ${healthUrl}`);
}

function waitForChildExit(child: ChildProcess, timeoutMs: number): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null) {
    return Promise.resolve();
  }
  return new Promise((resolve) => {
    const timer = setTimeout(resolve, timeoutMs);
    child.once("exit", () => {
      clearTimeout(timer);
      resolve();
    });
  });
}

async function terminateChild(child: ChildProcess): Promise<void> {
  if (child.exitCode !== null || child.signalCode !== null) {
    return;
  }
  child.kill("SIGTERM");
  await waitForChildExit(child, STOP_GRACE_MS);
  if (child.exitCode === null && child.signalCode === null) {
    child.kill("SIGKILL");
    await waitForChildExit(child, STOP_GRACE_MS);
  }
}

export type SidecarHandle = {
  baseUrl: string;
  sessionToken: string;
  stop: () => Promise<void>;
};

export async function startSidecar(rendererOrigin: string): Promise<SidecarHandle> {
  const port = await reserveEphemeralPort();
  const bind = `127.0.0.1:${port}`;
  const baseUrl = `http://${bind}`;
  const binaryPath = await resolveOrchBinaryPath();
  const sessionToken = createApiSessionToken();

  const child = spawn(binaryPath, ["serve", "--bind", bind, "--allow-origin", rendererOrigin, "--token-stdin"], {
    stdio: ["pipe", "pipe", "pipe"],
    env: { ...process.env },
    windowsHide: true,
  });

  const startupAbort = new AbortController();
  let stopped = false;
  let stopPromise: Promise<void> | null = null;

  child.stderr?.on("data", (chunk: Buffer) => {
    const line = chunk.toString("utf8").trim();
    if (line.length > 0) {
      console.error(`[orch sidecar] ${line}`);
    }
  });

  child.stdout?.on("data", (chunk: Buffer) => {
    const line = chunk.toString("utf8").trim();
    if (line.length > 0) {
      console.log(`[orch sidecar] ${line}`);
    }
  });

  child.on("error", (error) => {
    console.error("[orch sidecar] process error:", error);
  });

  child.stdin.on("error", (error) => {
    console.error("[orch sidecar] stdin error:", error);
  });
  child.stdin.end(`${sessionToken}\n`);

  child.on("exit", (code, sig) => {
    if (!stopped) {
      console.error(`[orch sidecar] exited unexpectedly (code=${code ?? "null"}, signal=${sig ?? "null"})`);
    }
  });

  try {
    await waitForHealth(baseUrl, startupAbort.signal);
  } catch (error) {
    startupAbort.abort();
    await terminateChild(child);
    throw error;
  }

  const stop = async (): Promise<void> => {
    if (stopPromise) {
      await stopPromise;
      return;
    }
    stopPromise = (async () => {
      stopped = true;
      startupAbort.abort();
      await terminateChild(child);
    })();
    await stopPromise;
  };

  process.once("exit", () => {
    if (!stopped && child.exitCode === null && child.signalCode === null) {
      child.kill("SIGKILL");
    }
  });

  return { baseUrl, sessionToken, stop };
}