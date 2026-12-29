//! Pure-Rust selector engine and tokenizer for The Relay.
//!
//! Designed to be depended on by path from the site's Cloudflare Worker (`wasm32-unknown-unknown`)
//! and tested natively with `cargo nextest`. Zero external dependencies, zero `unsafe`, zero
//! `wasm-bindgen`, and checked against `export/receiver/`.

#![forbid(unsafe_code)]

mod inputs;
mod json;
mod tlm3;

use inputs::Tokenizer;
use std::fmt;
use tlm3::Model;

pub use inputs::{
    Clock, DEFAULT_QUESTION, Fog, Lamp, MAX_INPUT_CHARS, MAX_PROMPT_TOKENS, PageState, Recording, Soap,
    submitted_question,
};
pub use tlm3::{ModelInfo, Workspace};

/// An error returned while loading assets or scoring a prompt.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error(&'static str);

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Error {}

/// One ranked recording returned for a question and page state.
#[derive(Debug, Clone, PartialEq)]
pub struct Ranked {
    /// Zero-based selector class index (`0..n_lines`).
    pub id: usize,
    /// One-based dial channel number (`1..=n_lines`).
    pub channel: u16,
    /// Canonical signed meaning of this recording.
    pub meaning: String,
    /// Audio filename under `/llm/audio/` (e.g. `theboard_72164.m4a`).
    pub media: String,
    /// Raw selector logit (`f32`).
    pub logit: f32,
    /// Full `n_lines`-way softmax probability (`f64`), matching `model.js`.
    pub prob: f64,
}

/// Immutable loaded Relay model, tokenizer, and recording table (`Send + Sync`).
pub struct Relay {
    model: Model,
    tokenizer: Tokenizer,
    recordings: Vec<Recording>,
}

impl Relay {
    /// Validate and load all four Relay assets from raw bytes:
    /// `relay.tlm3`, `vocab.json`, `oov_map.json`, and `utterances.json`.
    ///
    /// # Errors
    /// Returns an error if any asset fails binary, JSON, schema, caption round-trip,
    /// or class-count validation.
    pub fn load(
        weights_tlm3: &[u8],
        vocab_json: &[u8],
        aliases_json: &[u8],
        utterances_json: &[u8],
    ) -> Result<Self, Error> {
        let model = Model::from_tlm3(weights_tlm3).map_err(Error)?;
        let tokenizer = Tokenizer::load(vocab_json, aliases_json).map_err(Error)?;
        let recordings = tokenizer.load_recordings(utterances_json).map_err(Error)?;
        if model.info().n_lines != recordings.len() {
            return Err(Error("TLM3 class count does not match utterances count"));
        }
        Ok(Self { model, tokenizer, recordings })
    }

    /// Allocate a reusable scratch workspace for the transformer passes in
    /// [`Relay::ask_with`].
    #[must_use]
    pub fn workspace(&self) -> Workspace {
        self.model.workspace()
    }

    /// Return checkpoint geometry, feature flags, parameter count, and class count.
    #[must_use]
    pub fn info(&self) -> ModelInfo {
        self.model.info()
    }

    /// Return all signed recordings in channel order (`id == index`, `channel == index + 1`).
    #[must_use]
    pub fn recordings(&self) -> &[Recording] {
        &self.recordings
    }

    /// Tokenize and frame a question with its four page-state tokens, matching
    /// `export/receiver/inputs.mjs::encodePrompt`.
    #[must_use]
    pub fn encode_prompt(&self, question: &str, state: PageState) -> Vec<u16> {
        self.tokenizer.encode_prompt(question, state)
    }

    /// Rank recordings for `question` under `state`, returning up to `limit` choices
    /// (clamped to `1..=recordings.len()`).
    ///
    /// Convenience method that allocates a fresh [`Workspace`] per call; use
    /// [`Relay::ask_with`] with a `thread_local!` workspace on the Worker hot path.
    ///
    /// # Errors
    /// Returns an error only if an internal invariant is violated.
    pub fn ask(&self, question: &str, state: PageState, limit: usize) -> Result<Vec<Ranked>, Error> {
        let mut ws = self.workspace();
        self.ask_with(question, state, limit, &mut ws)
    }

    /// Rank recordings using a caller-owned reusable [`Workspace`] (no allocations inside the
    /// transformer loop).
    ///
    /// Note: like `encodePrompt`, an empty `question` encodes `[BOS, state..., PROMPT, REPLY]`.
    /// Callers mirroring the browser UI's empty-box behavior should pass raw input through
    /// [`submitted_question`] first.
    ///
    /// # Errors
    /// Returns an error if `ws` was created for a different model geometry.
    pub fn ask_with(
        &self,
        question: &str,
        state: PageState,
        limit: usize,
        ws: &mut Workspace,
    ) -> Result<Vec<Ranked>, Error> {
        let prefix = self.tokenizer.encode_prompt(question, state);
        self.rank_prefix(&prefix, limit, ws)
    }

    /// Score an already-encoded token prefix directly (useful for cross-engine parity checks).
    ///
    /// # Errors
    /// Returns an error if `prefix` is malformed or `ws` does not match this model.
    pub fn rank_prefix(
        &self,
        prefix: &[u16],
        limit: usize,
        ws: &mut Workspace,
    ) -> Result<Vec<Ranked>, Error> {
        let logits = self.model.score_prefix(prefix, ws).map_err(Error)?;
        let ranked = tlm3::rank_logits(logits, limit);
        Ok(ranked
            .into_iter()
            .map(|(id, logit, prob)| {
                let rec = &self.recordings[id];
                Ranked {
                    id,
                    channel: rec.channel,
                    meaning: rec.meaning.clone(),
                    media: rec.media.clone(),
                    logit,
                    prob,
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relay_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<Relay>();
    }

    #[test]
    fn rejects_corrupt_weights() {
        assert!(Relay::load(b"NOPE", b"{}", b"{}", b"{}").is_err());
    }
}
