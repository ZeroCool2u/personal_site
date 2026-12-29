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
		// The Worker renders pages and answers Range requests for the SQLite file.
		// Only /static, the Relay, icons, link preview and portrait come from storage.
		// A file in public/ that is not named here goes to the Worker first.
		assets: {
			htmlHandling: "none",
			notFoundHandling: "none",
			runWorkerFirst: [
				"/*", "!/static/*", "!/llm/*", "!/favicon.svg", "!/favicon.ico", "!/apple-touch-icon.png", "!/preview.png",
				"!/portrait-240.webp", "!/portrait-480.webp", "!/portrait.jpg",
				// The icon addresses of the site this one replaces. A phone that put that site on
				// its home screen years ago still asks for these.
				"!/favicon-16x16.png", "!/favicon-32x32.png", "!/android-chrome-192x192.png", "!/android-chrome-512x512.png",
				"!/site.webmanifest",
			],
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
