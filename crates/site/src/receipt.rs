//! The overclock receipt, as the Worker gives it: `/receipt?clock=3` and the file that
//! says which key signs them. What a receipt is and how it is signed is in the core crate;
//! this reads the key and the dry ice, and answers.

use site_core::{clock, processor, receipt, world};
use worker::{Env, Method, Response, Result};

use crate::state;

thread_local! {
    /// The key, once it has been read: deriving its public half is the slow part of signing.
    static READ: std::cell::RefCell<Option<std::rc::Rc<receipt::Key>>> = const { std::cell::RefCell::new(None) };
}

/// The key receipts are signed with, if this copy of the site has been given one.
fn key(env: &Env) -> Option<std::rc::Rc<receipt::Key>> {
    if let Some(key) = READ.with(|k| k.borrow().clone()) {
        return Some(key);
    }
    let key = std::rc::Rc::new(env.secret("RECEIPT_KEY").ok().and_then(|s| receipt::Key::from_hex(&s.to_string()))?);
    READ.with(|k| *k.borrow_mut() = Some(key.clone()));
    Some(key)
}

/// A plain-text answer that nothing downstream rewrites: what is signed has to arrive as
/// it was signed.
fn plain(body: String, status: u16, cache: &str) -> Result<Response> {
    let mut res = Response::ok(body)?.with_status(status);
    let h = res.headers_mut();
    h.set("content-type", "text/plain; charset=utf-8")?;
    h.set("cache-control", cache)?;
    h.set("access-control-allow-origin", "*")?;
    h.set("x-content-type-options", "nosniff")?;
    if world::SITE.draft {
        h.set("x-robots-tag", "noindex, nofollow")?;
    }
    Ok(res)
}

/// Anything but a read: an OPTIONS is told what is allowed, and the rest are refused.
fn not_a_read(method: &Method) -> Result<Response> {
    let mut res = if *method == Method::Options {
        Response::empty()?.with_status(204)
    } else {
        plain("A receipt is read, not sent: GET or HEAD.\n".to_string(), 405, "no-store")?
    };
    let h = res.headers_mut();
    h.set("allow", "GET, HEAD, OPTIONS")?;
    h.set("access-control-allow-origin", "*")?;
    h.set("access-control-allow-methods", "GET, HEAD, OPTIONS")?;
    Ok(res)
}

/// Who may sign receipts: one line in the form `ssh-keygen -Y verify` reads.
pub fn signers(env: &Env, method: &Method) -> Result<Response> {
    if !matches!(method, Method::Get | Method::Head) {
        return not_a_read(method);
    }
    match key(env) {
        Some(key) => plain(key.allowed_signers(), 200, "public, max-age=3600"),
        None => {
            plain("Receipts are not being signed on this copy of the site, so there is no key to publish.\n".to_string(), 404, "no-store")
        }
    }
}

/// A receipt for the speed asked for, if dry ice is holding it right now.
pub async fn give(env: &Env, origin: &str, method: &Method, asked: Option<&str>) -> Result<Response> {
    if !matches!(method, Method::Get | Method::Head) {
        return not_a_read(method);
    }
    let Some(key) = key(env) else {
        return plain("Receipts are not being signed on this copy of the site.\n".to_string(), 503, "no-store");
    };
    // The ice is read afresh, and the time on the receipt is the time it was read at. If
    // it cannot be read there is no receipt: nothing remembered from before is signed.
    let Ok((pool, now)) = state::fog_now(env).await else {
        return plain(
            "The dry ice could not be reached just now, so there is nothing to sign. Try again in a minute.\n".to_string(),
            503,
            "no-store",
        );
    };
    let wanted = clock::parse(asked);
    let r = clock::read(wanted, pool.grams());
    // The last of a pellet is less than a tenth of a gram for minutes, and it is not none.
    let have = if r.grams > 0.0 && r.grams < 0.1 { "under 0.1".to_string() } else { format!("{:.1}", (r.grams * 10.0).floor() / 10.0) };
    let (status, body) = match receipt::earned(r) {
        // A HEAD is owed the headers; signing is work nobody would see.
        Ok(_) if *method == Method::Head => (200, String::new()),
        Ok(need) => (200, key.sign(&receipt::lines(origin, now, r, &pool, need, &key))),
        Err(receipt::Refusal::Tripped) => (
            503,
            match r.minimum_g() {
                Some(need) => format!(
                    "No receipt: the processor has shut down. {} needs {need} g of dry ice and there are {have} g in the site.\nDrop some in ({origin}/fog) and ask again.\n",
                    clock::label(wanted)
                ),
                None => format!(
                    "No receipt: nothing holds {}. A full pot of dry ice holds as far as 4×, for about three minutes.\n",
                    clock::label(wanted)
                ),
            },
        ),
        Err(receipt::Refusal::Dry) => (
            409,
            format!(
                "No receipt: dry air holds {} by itself. A receipt is for a speed that only dry ice is holding, which starts just past {}.\nTry {origin}/receipt?clock=3 with two fresh pellets in the site ({origin}/fog).\n",
                clock::label(wanted),
                clock::label(processor::dry_ceiling())
            ),
        ),
        Err(receipt::Refusal::SteppedDown { held }) => (
            409,
            format!(
                "No receipt for {}: it needs {} g of dry ice and there are {have} g, so the page is running at {}.{}\n",
                clock::label(wanted),
                r.minimum_g().unwrap_or_default(),
                clock::label(r.effective),
                held.map_or_else(String::new, |c| format!(
                    "\nThat speed is itself held by the ice: {origin}/receipt?clock={}",
                    processor::asked(c)
                ))
            ),
        ),
    };
    let mut res = plain(body, status, "no-store")?;
    let h = res.headers_mut();
    if status == 200 {
        h.set("content-disposition", "inline; filename=\"overclock-receipt.txt\"")?;
    }
    if status == 503 {
        h.set("retry-after", &clock::COOL_S.to_string())?;
    }
    for (name, value) in processor::headers(r) {
        h.set(name, &value)?;
    }
    Ok(res)
}
