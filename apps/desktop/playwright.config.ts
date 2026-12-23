import path from "node:path";
import { fileURLToPath } from "node:url";
import { defineConfig, devices } from "@playwright/test";

const desktopRoot = path.dirname(fileURLToPath(import.meta.url));
export default defineConfig({
  testDir: path.join(desktopRoot, "e2e"),
  fullyParallel: false,
  forbidOnly: Boolean(process.env.CI),
  retries: process.env.CI ? 1 : 0,
  workers: 1,
  reporter: process.env.CI ? "github" : "list",
  globalSetup: path.join(desktopRoot, "e2e/global-setup.ts"),
  use: {
    baseURL: "http://127.0.0.1:4173",
    trace: "on-first-retry",
    locale: "en-US",
  },
  projects: [{ name: "chromium", use: { ...devices["Desktop Chrome"] } }],
  webServer: {
    command: "bash e2e/scripts/start-stack.sh",
    cwd: desktopRoot,
    port: 4173,
    reuseExistingServer: !process.env.CI,
    timeout: 240_000,
    env: {
      ...process.env,
      VITE_ORCH_API_URL: "http://127.0.0.1:9470",
      ORCH_E2E_SKIP_BUILD: process.env.CI ? "1" : "0",
      ORCH_E2E_FRESH_DATA: process.env.CI ? "1" : "0",
    },
  },
});