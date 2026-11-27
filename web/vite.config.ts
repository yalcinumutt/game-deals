import { tanstackStart } from "@tanstack/react-start/plugin/vite";
import viteReact from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  server: { port: 5173 },
  resolve: { tsconfigPaths: true },
  plugins: [
    tanstackStart(),
    // must come after the Start plugin
    viteReact(),
  ],
});
