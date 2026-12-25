import path from "path";
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// The page of hoshi2star-cli (plan WB, ADR-012), apart from the app: the
// program embeds what is written in dist-web/ (src-tauri/src/cli/web/).
export default defineConfig({
  root: path.resolve(__dirname, "src/web"),
  plugins: [react(), tailwindcss()],
  resolve: {
    alias: {
      "@": path.resolve(__dirname, "./src"),
    },
  },
  build: {
    outDir: path.resolve(__dirname, "dist-web"),
    // Outside the root of this configuration: Vite asks for a clear yes.
    emptyOutDir: true,
    // The policy of the server refuses `data:`: every file is a real one.
    assetsInlineLimit: 0,
  },
});
