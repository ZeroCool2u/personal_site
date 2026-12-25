//! The overclock receipt: a signed record of a speed the page's processor was held at by
//! dry ice, which a visitor can keep and anybody can check without asking the site again.
//!
//! The record is ten lines of plain ASCII. Under it is a signature in OpenSSH's own
//! format (`SSHSIG`, Ed25519 over a SHA-512 of the ten lines), so that the tool almost
//! everybody already has, `ssh-keygen -Y verify`, is the one that checks it. The layout
//! here follows the specification its proposer wrote for it, and the test at the bottom
//! reproduces that specification's worked example byte for byte.

use crate::clock::{self, Reading};
use crate::fog::{self, Pool};
use base64::Engine as _;
use base64::engine::general_purpose::{STANDARD, STANDARD_NO_PAD};
use ed25519_dalek::{Signer, SigningKey};
use sha2::{Digest, Sha256, Sha512};
use zeroize::Zeroize as _;

/// What the signature is for. A signature made for a receipt is good for nothing else.
pub const NAMESPACE: &str = "overclock-receipt";
/// The name the key goes by in the file that lists who may sign.
pub const PRINCIPAL: &str = "overclock@theolinnemann.com";
const BEGIN: &str = "-----BEGIN SSH SIGNATURE-----";
const END: &str = "-----END SSH SIGNATURE-----";
const KIND: &[u8] = b"ssh-ed25519";

/// A string as SSH writes one on the wire: its length in four bytes, then its bytes.
fn wire(out: &mut Vec<u8>, x: &[u8]) {
    out.extend_from_slice(&u32::try_from(x.len()).unwrap_or(u32::MAX).to_be_bytes());
    out.extend_from_slice(x);
}

/// The key receipts are signed with.
pub struct Key(SigningKey);

impl Key {
    /// From the secret as it is kept: the 32-byte seed as 64 hex characters. Anything
    /// else is no key at all.
    #[must_use]
    pub fn from_hex(hex: &str) -> Option<Key> {
        let hex = hex.trim();
        // Sixty-four hex digits and nothing else. The standard parser would take a sign.
        if hex.len() != 64 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
            return None;
        }
        let mut seed = [0_u8; 32];
        for (i, byte) in seed.iter_mut().enumerate() {
            *byte = u8::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok()?;
        }
        let key = Key(SigningKey::from_bytes(&seed));
        seed.zeroize();
        Some(key)
    }

    /// The public half as SSH writes it.
    fn public(&self) -> Vec<u8> {
        let mut blob = Vec::with_capacity(51);
        wire(&mut blob, KIND);
        wire(&mut blob, self.0.verifying_key().as_bytes());
        blob
    }

    /// The key's fingerprint, as `ssh-keygen` prints it.
    #[must_use]
    pub fn fingerprint(&self) -> String {
        format!("SHA256:{}", STANDARD_NO_PAD.encode(Sha256::digest(self.public())))
    }

    /// The one line a verifier needs: who may sign receipts, and with which key.
    #[must_use]
    pub fn allowed_signers(&self) -> String {
        format!("{PRINCIPAL} namespaces=\"{NAMESPACE}\" ssh-ed25519 {}\n", STANDARD.encode(self.public()))
    }

    /// Sign the lines of a record and give back the whole receipt: the lines, then the
    /// signature. Nothing in the lines comes from whoever asked.
    #[must_use]
    pub fn sign(&self, lines: &str) -> String {
        // What is signed is not the lines themselves but a small structure that names the
        // purpose and carries their SHA-512, so the signature cannot be passed off elsewhere.
        let mut signed = b"SSHSIG".to_vec();
        wire(&mut signed, NAMESPACE.as_bytes());
        wire(&mut signed, b"");
        wire(&mut signed, b"sha512");
        wire(&mut signed, &Sha512::digest(lines.as_bytes()));
        let mut signature = Vec::with_capacity(83);
        wire(&mut signature, KIND);
        wire(&mut signature, &self.0.sign(&signed).to_bytes());
        let mut armor = b"SSHSIG".to_vec();
        armor.extend_from_slice(&1_u32.to_be_bytes());
        wire(&mut armor, &self.public());
        wire(&mut armor, NAMESPACE.as_bytes());
        wire(&mut armor, b"");
        wire(&mut armor, b"sha512");
        wire(&mut armor, &signature);
        let text = STANDARD.encode(armor);
        let wrapped: Vec<&str> = text.as_bytes().chunks(70).map(|c| std::str::from_utf8(c).unwrap_or_default()).collect();
        format!("{lines}{BEGIN}\n{}\n{END}\n", wrapped.join("\n"))
    }
}

/// Why no receipt is given.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Refusal {
    /// The processor has shut down: nothing is running to give a receipt for.
    Tripped,
    /// Dry air holds that speed by itself, so there is nothing to certify.
    Dry,
    /// It is running slower than was asked. `held` is the speed it is at, if that one
    /// is itself held by ice and so could have a receipt.
    SteppedDown { held: Option<f32> },
}

/// A receipt is earned by a speed that is running as asked and that only the dry ice in
/// the site is holding. This gives the grams that speed needs.
///
/// # Errors
///
/// Says which of the three reasons applies when it has not been earned.
pub fn earned(r: Reading) -> Result<f64, Refusal> {
    if r.tripped() {
        return Err(Refusal::Tripped);
    }
    if r.effective < r.requested {
        let held = clock::needed_g(r.effective).is_some_and(|need| need > 0.0).then_some(r.effective);
        return Err(Refusal::SteppedDown { held });
    }
    match r.needed_g {
        Some(need) if need > 0.0 && r.grams > need => Ok(need),
        _ => Err(Refusal::Dry),
    }
}

/// How long the pool will go on holding a speed that needs `need` grams: the first
/// millisecond at which what is left is no longer more than that.
#[must_use]
pub fn holds_ms(pool: &Pool, need: f64) -> u64 {
    // A speed that needs no ice is not being held by any.
    if need <= 0.0 {
        return 0;
    }
    let (mut lo, mut hi) = (0, pool.gone_in_ms());
    while lo < hi {
        let mid = lo.midpoint(hi);
        let left: f64 = pool.ages_ms.iter().map(|age| fog::pellet_g(age.saturating_add(mid))).sum();
        if left > need { lo = mid + 1 } else { hi = mid }
    }
    lo
}

/// "2026-12-25T22:30:00Z" from milliseconds since the Unix epoch.
#[must_use]
pub fn rfc3339(ms: u64) -> String {
    let secs = ms / 1000;
    let stamp = crate::guest::utc_stamp(ms);
    // The date and the hour and minute are already worked out; this adds the seconds.
    let (date, time) = stamp.split_once(' ').unwrap_or((&stamp, "00:00 UTC"));
    format!("{date}T{}:{:02}Z", time.trim_end_matches(" UTC"), secs % 60)
}

/// The ten lines of a record. Every one of them is something the site worked out.
#[must_use]
pub fn lines(origin: &str, issued_ms: u64, r: Reading, pool: &Pool, need: f64, key: &Key) -> String {
    let pellets = pool.pellets();
    format!(
        "theolinnemann.com overclock receipt v1\nsite: {origin}\nissued: {}\nclock: {:.2}x\nspeed: {:.2} GHz\ntemp: {:.1} C\nice: {:.4} g ({pellets} {})\nneeded: {:.4} g\nhold: {} s\nkey: {}\n",
        rfc3339(issued_ms),
        r.effective,
        clock::ghz(r.effective),
        r.temp_c,
        (r.grams * 10_000.0).floor() / 10_000.0,
        if pellets == 1 { "pellet" } else { "pellets" },
        (need * 10_000.0).ceil() / 10_000.0,
        holds_ms(pool, need).div_ceil(1000).max(1),
        key.fingerprint()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::Verifier;

    const SEED: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
    /// 2026-12-25T22:30:00Z
    const ISSUED: u64 = 1_798_237_800_000;

    fn pot() -> Pool {
        Pool { ages_ms: vec![35_000, 37_000, 39_000, 41_000, 43_000, 45_000] }
    }

    #[test]
    fn the_worked_example_comes_out_byte_for_byte() {
        let key = Key::from_hex(SEED).unwrap();
        let pool = pot();
        let r = clock::read(3.5, pool.grams());
        let need = earned(r).unwrap();
        let receipt = key.sign(&lines("https://corner.theo.workers.dev", ISSUED, r, &pool, need, &key));
        let expected = "theolinnemann.com overclock receipt v1\n\
site: https://corner.theo.workers.dev\n\
issued: 2026-12-25T22:30:00Z\n\
clock: 3.50x\n\
speed: 7.10 GHz\n\
temp: 85.0 C\n\
ice: 54.1991 g (6 pellets)\n\
needed: 44.5109 g\n\
hold: 74 s\n\
key: SHA256:lbmsoA0yIEcEiVDRnMWuzm+nV+3ZEEpVIURqFoeSspg\n\
-----BEGIN SSH SIGNATURE-----\n\
U1NIU0lHAAAAAQAAADMAAAALc3NoLWVkMjU1MTkAAAAgA6EHv/POEL4dcN0Y50vAmWfk1j\n\
CbpQ1fHdyGZBJVMbgAAAARb3ZlcmNsb2NrLXJlY2VpcHQAAAAAAAAABnNoYTUxMgAAAFMA\n\
AAALc3NoLWVkMjU1MTkAAABA+J8ObnROregjbYuGiOBLP+LClh0Hpjrgzeq9h/5+iHW5cj\n\
A05/n2irM+Jhu9v8Ek4/8u0FFWo6kpDq11DP5RAQ==\n\
-----END SSH SIGNATURE-----\n";
        assert_eq!(receipt, expected);
        assert_eq!(receipt.len(), 574);
        assert_eq!(
            key.allowed_signers(),
            "overclock@theolinnemann.com namespaces=\"overclock-receipt\" ssh-ed25519 AAAAC3NzaC1lZDI1NTE5AAAAIAOhB7/zzhC+HXDdGOdLwJln5NYwm6UNXx3chmQSVTG4\n"
        );
    }

    #[test]
    fn the_signature_is_over_the_lines_and_a_changed_digit_breaks_it() {
        let key = Key::from_hex(SEED).unwrap();
        let signed_for = |lines: &str| {
            let mut signed = b"SSHSIG".to_vec();
            wire(&mut signed, NAMESPACE.as_bytes());
            wire(&mut signed, b"");
            wire(&mut signed, b"sha512");
            wire(&mut signed, &Sha512::digest(lines.as_bytes()));
            signed
        };
        let lines = "clock: 3.50x\n";
        let signature = key.0.sign(&signed_for(lines));
        assert!(key.0.verifying_key().verify(&signed_for(lines), &signature).is_ok());
        assert!(key.0.verifying_key().verify(&signed_for("clock: 4.00x\n"), &signature).is_err());
    }

    #[test]
    fn a_receipt_is_only_for_a_speed_that_ice_is_holding_as_asked() {
        let need = earned(clock::read(3.0, 20.0)).unwrap();
        assert!((need - 11.5924).abs() < 1e-3);
        assert_eq!(earned(clock::read(3.0, 0.0)), Err(Refusal::Tripped), "an empty pot at 3 has shut down");
        assert_eq!(earned(clock::read(4.5, 640.0)), Err(Refusal::Tripped), "nothing holds 4.5");
        assert_eq!(earned(clock::read(1.0, 60.0)), Err(Refusal::Dry), "frost at stock is not an overclock");
        assert_eq!(earned(clock::read(2.52, 60.0)), Err(Refusal::Dry), "dry air holds 2.52 by itself");
        assert!(earned(clock::read(2.53, 60.0)).is_ok(), "2.53 needs ice, whatever the state is called");
        assert_eq!(earned(clock::read(3.0, 10.0)), Err(Refusal::SteppedDown { held: None }), "stepped down to a dry speed");
        assert_eq!(earned(clock::read(4.0, 60.0)), Err(Refusal::SteppedDown { held: Some(3.5) }));
    }

    #[test]
    fn a_key_is_sixty_four_hex_characters_or_nothing() {
        assert!(Key::from_hex(&format!("  {SEED}\n")).is_some(), "the secret may carry a newline");
        assert!(Key::from_hex("").is_none() && Key::from_hex(&SEED[2..]).is_none() && Key::from_hex(&SEED.replace('0', "g")).is_none());
        assert!(Key::from_hex(&format!("+a{}", &SEED[2..])).is_none(), "a sign is not a hex digit, whatever the parser thinks");
    }

    #[test]
    fn the_time_is_written_to_the_second() {
        assert_eq!(rfc3339(ISSUED), "2026-12-25T22:30:00Z");
        assert_eq!(rfc3339(0), "1970-01-01T00:00:00Z");
        assert_eq!(rfc3339(1_709_210_096_789), "2024-02-29T12:34:56Z");
    }

    #[test]
    fn how_long_it_holds_agrees_with_the_instrument() {
        // Six fresh pellets hold 3.5 for 113.693 seconds, as the instrument's own table says.
        let fresh = Pool { ages_ms: vec![0; 6] };
        assert_eq!(holds_ms(&fresh, clock::needed_g(3.5).unwrap()), 113_693);
        assert_eq!(holds_ms(&Pool::default(), 11.6), 0);
        assert_eq!(holds_ms(&fresh, 0.0), 0, "a speed that needs no ice is not held by it");
    }
}
