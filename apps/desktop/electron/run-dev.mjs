import { spawn } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";

const desktopRoot = path.join(path.dirname(fileURLToPath(import.meta.url)), "..");
const viteDevServerUrl =
  process.env.MAIN_WINDOW_VITE_DEV_SERVER_URL ?? "http://127.0.0.1:5173";

const electronBinary = path.join(
  desktopRoot,
  "node_modules",
  "electron",
  "cli.js",
);

const child = spawn(process.execPath, [electronBinary, "."], {
  cwd: desktopRoot,
  stdio: "inherit",
  env: {
    ...process.env,
    MAIN_WINDOW_VITE_DEV_SERVER_URL: viteDevServerUrl,
  },
});

child.on("exit", (code, signal) => {
  if (signal) {
    process.kill(process.pid, signal);
    return;
  }
  process.exit(code ?? 0);
});