import * as esbuild from "esbuild";
import path from "node:path";
import { fileURLToPath } from "node:url";

const electronDir = path.dirname(fileURLToPath(import.meta.url));
const desktopRoot = path.join(electronDir, "..");

/** @type {import('esbuild').BuildOptions} */
const shared = {
  bundle: true,
  sourcemap: true,
  logLevel: "info",
  external: ["electron"],
};

await Promise.all([
  esbuild.build({
    ...shared,
    entryPoints: [path.join(electronDir, "main/index.ts")],
    platform: "node",
    format: "esm",
    outfile: path.join(desktopRoot, "dist-electron/main/index.js"),
    target: "node20",
  }),
  esbuild.build({
    ...shared,
    entryPoints: [path.join(electronDir, "preload/index.ts")],
    platform: "node",
    format: "cjs",
    outfile: path.join(desktopRoot, "dist-electron/preload/index.js"),
  }),
]);