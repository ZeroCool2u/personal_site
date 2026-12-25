import { bindings, defineConfig } from "cf/config";
import * as entrypoint from "./worker/index.ts" with { type: "cf-worker" };

export default defineConfig({
	worker: {
		name: "www",
		compatibilityDate: "2026-12-17",
		entrypoint,
		// Pages are rendered by the Worker. Only files under /static, the offline
		// database and the icon are served straight from storage.
		assets: {
			htmlHandling: "none",
			notFoundHandling: "none",
			runWorkerFirst: ["/*", "!/static/*", "!/theo.sqlite", "!/favicon.svg"],
		},
		env: {
			DB: bindings.d1({ name: "theo-site" }),
		},
		observability: {
			enabled: true,
			logs: { enabled: true },
		},
	},
});
