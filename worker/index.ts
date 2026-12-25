// The whole Worker is Rust (crates/site) compiled to WebAssembly.
// This file exists only because the bundler wants a JavaScript entry point.
export * from "./pkg/index.js";
export { default } from "./pkg/index.js";
