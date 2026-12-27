import path from "node:path";
import tailwindcss from "@tailwindcss/vite";
import { tanstackRouter } from "@tanstack/router-plugin/vite";
import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";
import packageJson from "./package.json" with { type: "json" };

const packagedElectronBuild = process.env.CODE_STUDIO_VITE_RELATIVE_BASE === "1";

/** Browser mode: the dev server adds the token printed by `cs serve`, so the page never holds it. */
const apiToken = process.env.CODE_STUDIO_API_TOKEN;
const apiProxy = {
  "/api": {
    target: process.env.CODE_STUDIO_API_BASE_URL ?? "http://127.0.0.1:9470",
    changeOrigin: true,
    headers: apiToken ? { Authorization: `Bearer ${apiToken}` } : undefined,
  },
};

export default defineConfig({
  base: packagedElectronBuild ? "./" : "/",
  define: {
    __APP_VERSION__: JSON.stringify(packageJson.version),
  },
  plugins: [
    tanstackRouter({
      target: "react",
      autoCodeSplitting: true,
      routesDirectory: "./src/presentation/routes",
    }),
    react(),
    tailwindcss(),
  ],
  resolve: {
    alias: {
      "@locales": path.resolve(__dirname, "../../locales"),
      "@": path.resolve(__dirname, "./src"),
    },
  },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    fs: { allow: [__dirname, path.resolve(__dirname, "../../locales")] },
    proxy: apiProxy,
  },
  preview: { proxy: apiProxy },
  envPrefix: ["VITE_"],
});
