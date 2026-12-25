import { bindings, defineConfig } from "cf/config";
import * as entrypoint from "./worker/index.ts" with { type: "cf-worker" };

export default defineConfig({
	worker: {
		name: "www",
		compatibilityDate: "2026-12-17",
		entrypoint,
		// Pages are rendered by the Worker, and so is the offline database, because the
		// Worker answers Range requests for it. Only /static and the icon come from storage.
		assets: {
			htmlHandling: "none",
			notFoundHandling: "none",
			runWorkerFirst: ["/*", "!/static/*", "!/favicon.svg"],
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
