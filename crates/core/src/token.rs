//! Signed, short-lived tokens for the two-step "preview, then confirm" flow.
//!
//! A visitor who wants to leave a mark first asks for a preview. The preview carries a
//! token that says exactly what will be written and until when. Confirming is a second,
//! explicit request with that token. The server stores nothing in between.

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use hmac::{Hmac, KeyInit, Mac};
use sha2::Sha256;

const SEP: char = '\u{1f}';

fn mac(secret: &[u8], payload: &[u8]) -> Vec<u8> {
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(secret).expect("HMAC accepts keys of any length");
    m.update(payload);
    m.finalize().into_bytes().to_vec()
}

/// Pack a purpose, an expiry and some fields into a signed token.
pub fn seal(secret: &[u8], purpose: &str, expires_ms: u64, fields: &[&str]) -> String {
    let mut payload = format!("{purpose}{SEP}{expires_ms}");
    for f in fields {
        payload.push(SEP);
        payload.push_str(f);
    }
    format!("{}.{}", URL_SAFE_NO_PAD.encode(payload.as_bytes()), URL_SAFE_NO_PAD.encode(mac(secret, payload.as_bytes())))
}

/// Check a token's signature, purpose and expiry, and return its fields.
pub fn open(secret: &[u8], purpose: &str, now_ms: u64, token: &str) -> Option<Vec<String>> {
    let (payload_b64, sig_b64) = token.split_once('.')?;
    let payload = URL_SAFE_NO_PAD.decode(payload_b64).ok()?;
    let sig = URL_SAFE_NO_PAD.decode(sig_b64).ok()?;
    let mut m = <Hmac<Sha256> as KeyInit>::new_from_slice(secret).ok()?;
    m.update(&payload);
    m.verify_slice(&sig).ok()?;
    let payload = String::from_utf8(payload).ok()?;
    let mut parts = payload.split(SEP);
    if parts.next()? != purpose {
        return None;
    }
    let expires: u64 = parts.next()?.parse().ok()?;
    if now_ms > expires {
        return None;
    }
    Some(parts.map(str::to_string).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_token_round_trips() {
        let t = seal(b"secret", "wave", 2_000, &["salute", "agent", "claude"]);
        assert_eq!(open(b"secret", "wave", 1_000, &t).unwrap(), vec!["salute", "agent", "claude"]);
    }

    #[test]
    fn tampering_expiry_wrong_purpose_and_wrong_key_all_fail() {
        let t = seal(b"secret", "wave", 2_000, &["salute"]);
        assert!(open(b"secret", "wave", 2_001, &t).is_none(), "expired");
        assert!(open(b"secret", "cell", 1_000, &t).is_none(), "wrong purpose");
        assert!(open(b"other", "wave", 1_000, &t).is_none(), "wrong key");
        let (p, s) = t.split_once('.').unwrap();
        let forged = format!("{}.{s}", URL_SAFE_NO_PAD.encode(format!("wave{SEP}9999999999999{SEP}salute")));
        assert!(open(b"secret", "wave", 1_000, &forged).is_none(), "forged payload");
        assert!(open(b"secret", "wave", 1_000, p).is_none(), "no signature");
        assert!(open(b"secret", "wave", 1_000, "").is_none());
    }

    #[test]
    fn fields_may_contain_anything_but_the_separator() {
        let text = "line one\nline two | with . dots & symbols";
        let t = seal(b"k", "cell", 10, &[text, ""]);
        assert_eq!(open(b"k", "cell", 5, &t).unwrap(), vec![text.to_string(), String::new()]);
    }
}
