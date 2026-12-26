//! Exact port of `export/receiver/inputs.mjs` and `export/receiver/page.js`.
//!
//! Visitor input can never inject special delimiter tokens (`0..7`) or page state tokens
//! (`16..27`). Contractions, ASCII word boundaries, suffix stemming, and OOV alias lookups
//! match the browser receiver identically.

use crate::json::{self, Value};

/// The question the browser receiver asks when a visitor submits an empty box.
pub const DEFAULT_QUESTION: &str = "Is anybody there?";
/// Maximum number of question tokens included in a prompt prefix (reserving 33 of 64 slots).
pub const MAX_PROMPT_TOKENS: usize = 24;
/// Browser submission limit, in UTF-16 code units.
pub const MAX_INPUT_CHARS: usize = 200;

// Exact ECMAScript WhiteSpace + LineTerminator set (25 scalars: includes U+FEFF BOM,
// excludes U+0085 NEL). Explicit match avoids linking std's Unicode White_Space table in Wasm.
const fn is_js_whitespace(c: char) -> bool {
    matches!(
        c,
        '\u{0009}'..='\u{000D}'
            | '\u{0020}'
            | '\u{00A0}'
            | '\u{1680}'
            | '\u{2000}'..='\u{200A}'
            | '\u{2028}'
            | '\u{2029}'
            | '\u{202F}'
            | '\u{205F}'
            | '\u{3000}'
            | '\u{FEFF}'
    )
}

fn js_trim(input: &str) -> &str {
    input.trim_matches(is_js_whitespace)
}

/// Mirror home Send (`talk_controller.js`) before calling [`crate::Relay::ask`] or
/// [`crate::Relay::ask_with`].
///
/// Trims with ECMAScript whitespace rules, substitutes [`DEFAULT_QUESTION`] if empty, and clamps
/// to [`MAX_INPUT_CHARS`] (200) UTF-16 code units. A split surrogate at the slice boundary becomes
/// `U+FFFD` (a non-word, non-whitespace separator), which trims and tokenizes identically to the
/// dangling UTF-16 surrogate produced by JavaScript's `.slice(0, 200)`.
#[must_use]
pub fn submitted_question(raw: &str) -> String {
    let text = js_trim(raw);
    if text.is_empty() {
        return DEFAULT_QUESTION.to_owned();
    }
    if text.len() <= MAX_INPUT_CHARS {
        return text.to_owned();
    }
    let units: Vec<u16> = text.encode_utf16().take(MAX_INPUT_CHARS).collect();
    String::from_utf16_lossy(&units)
}

const VOCAB_SIZE: usize = 512;
const BOS: u16 = 1;
const PROMPT: u16 = 4;
const REPLY: u16 = 5;
const UNK: u16 = 6;

const SPECIAL_TOKENS: [&str; 7] = ["<PAD>", "<BOS>", "<EOS>", "<SEP>", "<PROMPT>", "<REPLY>", "<UNK>"];

const STATE_TOKENS: [&str; 11] = [
    "<LAMP_OFF>",
    "<LAMP_ON>",
    "<LAMP_X>",
    "<FOG_CLEAR>",
    "<FOG_LOW>",
    "<FOG_HEAVY>",
    "<SOAP_OFF>",
    "<SOAP_ON>",
    "<CLK_STOCK>",
    "<CLK_WARM>",
    "<CLK_HOT>",
];

const SUFFIXES: [(&str, &str); 11] = [
    ("ies", "y"),
    ("es", ""),
    ("s", ""),
    ("ied", "y"),
    ("ed", ""),
    ("ed", "e"),
    ("ing", ""),
    ("ing", "e"),
    ("er", ""),
    ("er", "e"),
    ("ly", ""),
];

fn expand_contraction(word: &str) -> Option<&'static str> {
    match word {
        "don't" => Some("do not"),
        "doesn't" => Some("does not"),
        "didn't" => Some("did not"),
        "can't" | "cannot" => Some("can not"),
        "won't" => Some("will not"),
        "isn't" => Some("is not"),
        "aren't" => Some("are not"),
        "wasn't" => Some("was not"),
        "weren't" => Some("were not"),
        "haven't" => Some("have not"),
        "hasn't" => Some("has not"),
        "shouldn't" => Some("should not"),
        "wouldn't" => Some("would not"),
        "couldn't" => Some("could not"),
        "it's" => Some("it is"),
        "that's" => Some("that is"),
        "there's" => Some("there is"),
        "what's" => Some("what is"),
        "who's" => Some("who is"),
        "where's" => Some("where is"),
        "we're" => Some("we are"),
        "you're" => Some("you are"),
        "they're" => Some("they are"),
        "we've" => Some("we have"),
        "you've" => Some("you have"),
        "i've" => Some("i have"),
        "i'll" => Some("i will"),
        "we'll" => Some("we will"),
        "you'll" => Some("you will"),
        "i'm" => Some("i am"),
        "let's" => Some("let us"),
        _ => None,
    }
}

/// State of the one-bit memory lamp on the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Lamp {
    Off,
    On,
    #[default]
    Unknown,
}

impl Lamp {
    #[must_use]
    pub const fn token_id(self) -> u16 {
        match self {
            Self::Off => 16,
            Self::On => 17,
            Self::Unknown => 18,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
            Self::Unknown => "x",
        }
    }
}

/// State of the shared dry-ice fog on the page.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Fog {
    #[default]
    Clear,
    Low,
    Heavy,
}

impl Fog {
    /// Convert remaining dry-ice mass in grams using the browser receiver's exact thresholds
    /// (`export/receiver/page.js`: heavy from `10.0 g`, low above `0.0 g`, clear otherwise).
    #[must_use]
    pub fn from_grams(grams: f64) -> Self {
        if !grams.is_finite() || grams <= 0.0 {
            Self::Clear
        } else if grams >= 10.0 {
            Self::Heavy
        } else {
            Self::Low
        }
    }

    #[must_use]
    pub const fn token_id(self) -> u16 {
        match self {
            Self::Clear => 19,
            Self::Low => 20,
            Self::Heavy => 21,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Clear => "clear",
            Self::Low => "low",
            Self::Heavy => "heavy",
        }
    }
}

/// Whether soap bubbles are active on the fog (forced off in clear air).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Soap {
    #[default]
    Off,
    On,
}

impl Soap {
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Off => "off",
            Self::On => "on",
        }
    }
}

/// State of the simulated page processor clock.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum Clock {
    #[default]
    Stock,
    Warm,
    Hot,
}

impl Clock {
    /// Convert effective clock multiplier using the browser receiver's exact thresholds
    /// (`export/receiver/page.js`: hot at `>= 2.5`, warm above `1.0`, stock otherwise).
    #[must_use]
    pub fn from_multiplier(effective_clock: f32) -> Self {
        if !effective_clock.is_finite() || effective_clock <= 1.0 {
            Self::Stock
        } else if effective_clock >= 2.5 {
            Self::Hot
        } else {
            Self::Warm
        }
    }

    #[must_use]
    pub const fn token_id(self) -> u16 {
        match self {
            Self::Stock => 24,
            Self::Warm => 25,
            Self::Hot => 26,
        }
    }

    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stock => "stock",
            Self::Warm => "warm",
            Self::Hot => "hot",
        }
    }
}

/// The four live site readings passed to the model before every question.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PageState {
    pub lamp: Lamp,
    pub fog: Fog,
    pub soap: Soap,
    pub clock: Clock,
}

impl PageState {
    /// Normalize soap to `Soap::Off` when the air is clear, matching `page.js`.
    #[must_use]
    pub const fn effective_soap(self) -> Soap {
        match self.fog {
            Fog::Clear => Soap::Off,
            Fog::Low | Fog::Heavy => self.soap,
        }
    }

    /// Return the four state token IDs in exact model prefix order.
    #[must_use]
    pub const fn token_ids(self) -> [u16; 4] {
        let soap_id = match self.effective_soap() {
            Soap::Off => 22,
            Soap::On => 23,
        };
        [self.lamp.token_id(), self.fog.token_id(), soap_id, self.clock.token_id()]
    }
}

/// One signed recording from `utterances.json`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Recording {
    /// Zero-based selector class index (`0..count`).
    pub id: usize,
    /// One-based dial channel number (`1..=count`).
    pub channel: u16,
    /// Original WAV filename (e.g. `theboard_72164.wav`).
    pub file: String,
    /// Deploy-time audio filename under `/llm/audio/` (e.g. `theboard_72164.m4a`).
    pub media: String,
    /// Canonical signed meaning shown to visitors.
    pub meaning: String,
}

pub(crate) struct Tokenizer {
    ids: Vec<(String, u16)>,
    aliases: Vec<(String, String)>,
}

impl Tokenizer {
    pub(crate) fn load(vocab_json: &[u8], aliases_json: &[u8]) -> Result<Self, &'static str> {
        let vocab_val = json::parse(vocab_json)?;
        if vocab_val.as_object().is_none() {
            return Err("vocab.json must be an object");
        }
        if vocab_val.get("version").and_then(Value::as_usize) != Some(2) {
            return Err("unsupported vocab version");
        }
        let tokens = vocab_val.get("tokens").and_then(Value::as_array).ok_or("missing vocab tokens")?;
        if tokens.len() != VOCAB_SIZE {
            return Err("vocab must have 512 tokens");
        }
        let mut ids = Vec::with_capacity(VOCAB_SIZE);
        for (i, tok) in tokens.iter().enumerate() {
            let word = tok.as_str().ok_or("non-string vocab token")?;
            let id = u16::try_from(i).map_err(|_| "vocab index overflow")?;
            ids.push((word.to_string(), id));
        }
        ids.sort_by(|a, b| a.0.cmp(&b.0));
        if ids.windows(2).any(|w| w[0].0 == w[1].0) {
            return Err("duplicate vocab token");
        }
        for (i, expected) in SPECIAL_TOKENS.iter().enumerate() {
            if tokens[i].as_str() != Some(*expected) {
                return Err("special token ID mismatch");
            }
        }
        let state_val = vocab_val.get("state_tokens").ok_or("missing state_tokens")?;
        if state_val.as_object().is_none() {
            return Err("state_tokens must be an object");
        }
        for (i, expected) in STATE_TOKENS.iter().enumerate() {
            let expected_id = 16 + i;
            let got = ids.binary_search_by(|(k, _)| k.as_str().cmp(*expected)).ok().map(|idx| usize::from(ids[idx].1));
            if got != Some(expected_id) || state_val.get(expected).and_then(Value::as_usize) != Some(expected_id) {
                return Err("state token ID mismatch");
            }
        }

        let alias_val = json::parse(aliases_json)?;
        let alias_entries = alias_val.as_object().ok_or("oov_map.json must be an object")?;
        let mut aliases = Vec::with_capacity(alias_entries.len());
        for (k, v) in alias_entries {
            let target = v.as_str().ok_or("non-string OOV alias target")?;
            aliases.push((k.clone(), target.to_string()));
        }
        // Keep last value for any duplicate key (matching JS Object.entries), then sort by key.
        aliases.sort_by(|a, b| a.0.cmp(&b.0));
        let mut deduped: Vec<(String, String)> = Vec::with_capacity(aliases.len());
        for (k, v) in aliases {
            if let Some(last) = deduped.last_mut()
                && last.0 == k
            {
                last.1 = v;
            } else {
                deduped.push((k, v));
            }
        }
        Ok(Self { ids, aliases: deduped })
    }

    fn id_of(&self, word: &str) -> Option<u16> {
        self.ids.binary_search_by(|(k, _)| k.as_str().cmp(word)).ok().map(|idx| self.ids[idx].1)
    }

    fn lookup(&self, word: &str) -> Option<u16> {
        if let Some(id) = self.id_of(word) {
            return Some(id);
        }
        let mapped = self
            .aliases
            .binary_search_by(|(k, _)| k.as_str().cmp(word))
            .ok()
            .map(|idx| self.aliases[idx].1.as_str())?;
        self.id_of(mapped)
    }

    fn resolve(&self, word: &str) -> u16 {
        if let Some(hit) = self.lookup(word) {
            return hit;
        }
        let mut stem = String::with_capacity(word.len() + 1);
        for &(suffix, ending) in &SUFFIXES {
            if word.len() <= suffix.len() + 2 || !word.ends_with(suffix) {
                continue;
            }
            stem.clear();
            stem.push_str(&word[..word.len() - suffix.len()]);
            stem.push_str(ending);
            if let Some(id) = self.lookup(&stem) {
                return id;
            }
            if matches!(suffix, "ed" | "ing" | "er") && stem.len() >= 3 {
                let b = stem.as_bytes();
                if b[b.len() - 1] == b[b.len() - 2]
                    && let Some(id) = self.lookup(&stem[..stem.len() - 1])
                {
                    return id;
                }
            }
        }
        UNK
    }

    /// Tokenize text identically to `export/receiver/inputs.mjs::tokenize`.
    pub(crate) fn tokenize(&self, input: &str, limit: usize) -> Vec<u16> {
        if limit == 0 {
            return Vec::new();
        }
        // Step 1-2: replace curly right apostrophe U+2019 with ASCII '\'' and lowercase
        // (matching JS String.prototype.toLowerCase() for every ASCII-producing Unicode scalar
        // without linking std's full Unicode case-folding tables into wasm32).
        let lowered = lowercase_for_relay(input);
        // Step 3: expand contractions matching JS `/\b[a-z]+(?:'[a-z]+)?\b/g` (ASCII \w = [A-Za-z0-9_]).
        let expanded = expand_all_contractions(&lowered);
        // Step 4: match `/[<>/.,?!:\n]|[a-z]+|[0-9]+/g`.
        let bytes = expanded.as_bytes();
        let mut seq = Vec::with_capacity(limit.min(32));
        let mut i = 0;
        while i < bytes.len() && seq.len() < limit {
            let b = bytes[i];
            let token = if matches!(b, b'<' | b'>' | b'/' | b'.' | b',' | b'?' | b'!' | b':' | b'\n') {
                let s = &expanded[i..=i];
                i += 1;
                s
            } else if b.is_ascii_lowercase() {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                    i += 1;
                }
                &expanded[start..i]
            } else if b.is_ascii_digit() {
                let start = i;
                while i < bytes.len() && bytes[i].is_ascii_digit() {
                    i += 1;
                }
                &expanded[start..i]
            } else {
                i += 1;
                continue;
            };
            let id = self.resolve(token);
            seq.push(if id >= 7 && !(16..27).contains(&id) { id } else { UNK });
        }
        seq
    }

    /// Encode a question and page state identically to `export/receiver/inputs.mjs::encodePrompt`.
    pub(crate) fn encode_prompt(&self, input: &str, state: PageState) -> Vec<u16> {
        let tokens = self.tokenize(js_trim(input), MAX_PROMPT_TOKENS);
        let st = state.token_ids();
        let mut prefix = Vec::with_capacity(7 + tokens.len());
        prefix.push(BOS);
        prefix.extend_from_slice(&st);
        prefix.push(PROMPT);
        prefix.extend_from_slice(&tokens);
        prefix.push(REPLY);
        prefix
    }

    /// Parse and strictly validate `utterances.json` identically to `inputs.mjs::validateVoices`.
    pub(crate) fn load_recordings(&self, utterances_json: &[u8]) -> Result<Vec<Recording>, &'static str> {
        let val = json::parse(utterances_json)?;
        if val.as_object().is_none() {
            return Err("utterances.json must be an object");
        }
        if val.get("version").and_then(Value::as_usize) != Some(2) {
            return Err("unsupported utterances version");
        }
        if val.get("source_status").and_then(Value::as_str) != Some("signed_off") {
            return Err("utterances not signed off");
        }
        let count = val.get("count").and_then(Value::as_usize).ok_or("missing utterances count")?;
        let arr = val.get("utterances").and_then(Value::as_array).ok_or("missing utterances array")?;
        if count == 0 || arr.len() != count {
            return Err("utterances count mismatch");
        }
        let mut out = Vec::with_capacity(count);
        let mut meanings: Vec<&str> = Vec::with_capacity(count);
        let mut prev_file: Option<&str> = None;
        for (i, item) in arr.iter().enumerate() {
            if item.as_object().is_none() {
                return Err("utterance row must be an object");
            }
            if item.get("id").and_then(Value::as_usize) != Some(i) {
                return Err("utterance id order mismatch");
            }
            let file = item.get("file").and_then(Value::as_str).ok_or("missing utterance file")?;
            if !is_board_wav(file) {
                return Err("invalid utterance wav filename");
            }
            if let Some(prev) = prev_file
                && file <= prev
            {
                return Err("utterances not sorted by file");
            }
            prev_file = Some(file);
            let media = item.get("media").and_then(Value::as_str).ok_or("missing utterance media")?;
            if media.strip_suffix(".m4a") != file.strip_suffix(".wav") {
                return Err("invalid utterance media filename");
            }
            let meaning = item.get("meaning").and_then(Value::as_str).ok_or("missing utterance meaning")?;
            let expected_ids = item.get("token_ids").and_then(Value::as_array).ok_or("missing utterance token_ids")?;
            let actual_ids = self.tokenize(meaning, 64);
            if actual_ids.is_empty() || actual_ids.contains(&UNK) || actual_ids.len() != expected_ids.len() {
                return Err("utterance caption tokenization mismatch");
            }
            for (&actual, exp) in actual_ids.iter().zip(expected_ids) {
                if exp.as_usize() != Some(usize::from(actual)) {
                    return Err("utterance token_ids mismatch");
                }
            }
            meanings.push(meaning);
            let channel = u16::try_from(i + 1).map_err(|_| "channel overflow")?;
            out.push(Recording {
                id: i,
                channel,
                file: file.to_string(),
                media: media.to_string(),
                meaning: meaning.to_string(),
            });
        }
        meanings.sort_unstable();
        if meanings.windows(2).any(|w| w[0] == w[1]) {
            return Err("duplicate utterance meaning");
        }
        Ok(out)
    }
}

/// Exact lowercase equivalence to JS `input.replace(/’/g, "'").toLowerCase()` for all tokens
/// matched by `/[<>/.,?!:\n]|[a-z]+|[0-9]+/g` and `\b` boundaries. Across all 1,114,112
/// Unicode scalars, only `U+0130` (`'İ'` -> `"i\u{0307}"`) and `U+212A` (`'K'` -> `'k'`)
/// lowercase to an ASCII letter.
fn lowercase_for_relay(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '\u{2019}' => out.push('\''),
            'A'..='Z' => out.push(ch.to_ascii_lowercase()),
            '\u{0130}' => out.push_str("i\u{0307}"),
            '\u{212A}' => out.push('k'),
            _ => out.push(ch),
        }
    }
    out
}

fn is_board_wav(name: &str) -> bool {
    let Some(rest) = name.strip_prefix("theboard_") else {
        return false;
    };
    let Some(digits) = rest.strip_suffix(".wav") else {
        return false;
    };
    !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit())
}

#[inline]
fn is_js_word_byte(b: u8) -> bool {
    b.is_ascii_alphanumeric() || b == b'_'
}

/// Exact equivalent of JS `.replace(/\b[a-z]+(?:'[a-z]+)?\b/g, w => contractions.get(w) ?? w)`
/// on an already-lowercased UTF-8 string.
fn expand_all_contractions(lowered: &str) -> String {
    let bytes = lowered.as_bytes();
    let mut out = String::with_capacity(lowered.len() + 16);
    let mut last = 0;
    let mut i = 0;
    while i < bytes.len() {
        // Match can only start at an ASCII lowercase letter preceded by a non-\w boundary.
        let at_word_start = i == 0 || !is_js_word_byte(bytes[i - 1]);
        if at_word_start && bytes[i].is_ascii_lowercase() {
            let start = i;
            while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                i += 1;
            }
            // Optional `'([a-z]+)` part if apostrophe is immediately followed by `[a-z]`.
            if i + 1 < bytes.len() && bytes[i] == b'\'' && bytes[i + 1].is_ascii_lowercase() {
                let apos = i;
                i += 1;
                while i < bytes.len() && bytes[i].is_ascii_lowercase() {
                    i += 1;
                }
                // Trailing `\b`: next byte must not be a JS word byte.
                if i == bytes.len() || !is_js_word_byte(bytes[i]) {
                    let word = &lowered[start..i];
                    if let Some(rep) = expand_contraction(word) {
                        out.push_str(&lowered[last..start]);
                        out.push_str(rep);
                        last = i;
                    }
                } else {
                    // JS regex backtracks to the pre-apostrophe `[a-z]+` only if `'` was a `\b`
                    // (`'` is non-\w, so `apos` IS a word boundary for the first `[a-z]+`).
                    let word = &lowered[start..apos];
                    if let Some(rep) = expand_contraction(word) {
                        out.push_str(&lowered[last..start]);
                        out.push_str(rep);
                        last = apos;
                    }
                }
            } else if i == bytes.len() || !is_js_word_byte(bytes[i]) {
                let word = &lowered[start..i];
                if let Some(rep) = expand_contraction(word) {
                    out.push_str(&lowered[last..start]);
                    out.push_str(rep);
                    last = i;
                }
            }
        } else {
            i += 1;
        }
    }
    out.push_str(&lowered[last..]);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contraction_boundaries_match_js_regex() {
        assert_eq!(expand_all_contractions("don't can't cannot i'm let's"), "do not can not can not i am let us");
        assert_eq!(expand_all_contractions("foo_don't 1can't don't1 cannot's"), "foo_don't 1can't don't1 cannot's");
        assert_eq!(expand_all_contractions("cannot'a1 don't's cannot't's"), "can not'a1 do not's cannot't's");
        assert_eq!(expand_all_contractions("don't?"), "do not?");
    }

    #[test]
    fn state_thresholds_and_clear_air_soap_rule_match_page_js() {
        assert_eq!(Fog::from_grams(0.0), Fog::Clear);
        assert_eq!(Fog::from_grams(-1.0), Fog::Clear);
        assert_eq!(Fog::from_grams(0.0001), Fog::Low);
        assert_eq!(Fog::from_grams(9.9999), Fog::Low);
        assert_eq!(Fog::from_grams(10.0), Fog::Heavy);
        assert_eq!(Clock::from_multiplier(1.0), Clock::Stock);
        assert_eq!(Clock::from_multiplier(1.5), Clock::Warm);
        assert_eq!(Clock::from_multiplier(2.49), Clock::Warm);
        assert_eq!(Clock::from_multiplier(2.5), Clock::Hot);
        let clear_soapy = PageState { lamp: Lamp::On, fog: Fog::Clear, soap: Soap::On, clock: Clock::Hot };
        assert_eq!(clear_soapy.effective_soap(), Soap::Off);
        assert_eq!(clear_soapy.token_ids(), [17, 19, 22, 26]);
        let heavy_soapy = PageState { lamp: Lamp::Off, fog: Fog::Heavy, soap: Soap::On, clock: Clock::Stock };
        assert_eq!(heavy_soapy.token_ids(), [16, 21, 23, 24]);
    }
}
