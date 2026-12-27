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
		// answers Range requests for it. Only /static, the Relay's files, the icons and the
		// picture a pasted link is given come from storage. A file added to public/ that is
		// not named here is never served: the Worker answers for its address first.
		assets: {
			htmlHandling: "none",
			notFoundHandling: "none",
			runWorkerFirst: ["/*", "!/static/*", "!/llm/*", "!/favicon.svg", "!/favicon.ico", "!/apple-touch-icon.png", "!/preview.png"],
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
