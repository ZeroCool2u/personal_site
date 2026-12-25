import { bindings, defineConfig, exports } from "cf/config";
import * as entrypoint from "./worker/index.ts" with { type: "cf-worker" };

// The site is "www". A draft goes up beside it under another name: WORKER_NAME=corner.
const name = process.env.WORKER_NAME ?? "www";

export default defineConfig({
	worker: {
		name,
		// One small object per page holds that page's live connections. See crates/site/src/room.rs.
		exports: {
			Room: exports.durableObject({ storage: "sqlite" }),
		},
		compatibilityDate: "2026-12-17",
		entrypoint,
		// Pages are rendered by the Worker, and so is the SQLite file, because the Worker
		// answers Range requests for it. Only /static and the icon come from storage.
		assets: {
			htmlHandling: "none",
			notFoundHandling: "none",
			runWorkerFirst: ["/*", "!/static/*", "!/llm/*", "!/favicon.svg"],
		},
		env: {
			DB: bindings.d1({ name: "theo-site" }),
			ROOM: bindings.durableObject({ worker: name, exportName: "Room" }),
		},
		observability: {
			enabled: true,
			logs: { enabled: true },
		},
	},
});
