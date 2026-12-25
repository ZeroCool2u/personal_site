import { bindings, defineConfig } from "cf/config";
import * as entrypoint from "./worker/index.ts" with { type: "cf-worker" };

export default defineConfig({
	worker: {
		// The site is "www". A draft goes up beside it under another name: WORKER_NAME=corner.
		name: process.env.WORKER_NAME ?? "www",
		compatibilityDate: "2026-12-17",
		entrypoint,
		// Pages are rendered by the Worker, and so is the SQLite file, because the Worker
		// answers Range requests for it. Only /static and the icon come from storage.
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
