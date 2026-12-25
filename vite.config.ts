import { cloudflare } from "@cloudflare/vite-plugin";
import { defineConfig } from "vite-plus";

// The site is a Rust Worker. Vite is only here because Cloudflare's `cf` CLI
// bundles and uploads Workers through it.
export default defineConfig({
	plugins: [cloudflare()],
});
