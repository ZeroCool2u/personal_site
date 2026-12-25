//! The parts of the site that exist only because they are fun: the teapot, the random
//! page, the 2001 edition and the modem.

use crate::Visit;
use futures_util::stream;
use site_core::dialup;
use site_core::negotiate::Format;
use site_core::world;
use std::time::Duration;
use worker::{Delay, Error, Response, Result, js_sys};

/// A number nobody chose.
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "from 0 up to 2^53, which a u64 holds exactly")]
fn dice() -> u64 {
    (js_sys::Math::random() * 9_007_199_254_740_991.0) as u64
}

/// One of `n` things, chosen by nobody. With nothing to choose from, the first.
#[must_use]
pub fn one_of(n: usize) -> usize {
    let n = u64::try_from(n).unwrap_or(u64::MAX).max(1);
    usize::try_from(dice() % n).unwrap_or(0)
}

/// Any listed page, chosen without thought.
pub fn random_page(v: &Visit) -> Result<Response> {
    let pages: Vec<&world::Page> = world::listed().collect();
    let page = pages[one_of(pages.len())];
    let mut res = Response::empty()?.with_status(302);
    res.headers_mut().set("location", &v.ctx.url(&page.path(), v.format))?;
    res.headers_mut().set("cache-control", "no-store")?;
    Ok(res)
}

/// The teapot. It is not negotiable: whatever was asked for, it is plain text, it is
/// `200 OK`, and it weighs exactly 418 bytes. `no-transform` keeps anything on the way from
/// compressing it, so the Content-Length a visitor sees is the capacity of the pot.
pub fn teapot() -> Result<Response> {
    let mut res = Response::ok(site_core::audit::teapot())?;
    let h = res.headers_mut();
    h.set("content-type", "text/plain; charset=utf-8")?;
    h.set("cache-control", "no-transform")?;
    h.set("x-content-type-options", "nosniff")?;
    Ok(res)
}

/// Send a finished response again, slowly. The bytes are the same; only the clock differs.
pub async fn at_modem_speed(mut res: Response, baud: u32, format: Format, hang_up: &str) -> Result<Response> {
    let status = res.status_code();
    let headers = res.headers().clone();
    let mut body = res.text().await?;
    // A terminal gets to watch the call being placed. A browser only gets the wait.
    if matches!(format, Format::Text | Format::Markdown) {
        let (open, close) = if format == Format::Markdown { ("```text\n", "```\n") } else { ("", "") };
        body = format!("{open}ATZ\nOK\nATDT theolinnemann.com\n{}\n{close}\n{body}\n{open}NO CARRIER\n{close}", dialup::connect(baud));
    }
    // In a browser the head and the menu arrive at once. Only the page itself is slow, so
    // only the page counts towards the estimate.
    let paced = match (format, body.find("<main")) {
        (Format::Html, Some(at)) => body.len() - at,
        _ => body.len(),
    };
    let seconds = dialup::seconds(paced, baud);
    let mut opening = String::new();
    if format == Format::Html {
        if let Some(at) = body.find("<div class=\"wrap\">\n") {
            let banner = format!(
                "<p class=\"modem\">{} &middot; This page is arriving at {} on purpose and will take about {seconds} seconds. <a href=\"{}\">Hang up and load it at full speed</a></p>\n",
                dialup::connect(baud),
                dialup::name(baud),
                site_core::html::escape(hang_up)
            );
            body.insert_str(at + 19, &banner);
        }
        if let Some(at) = body.find("<main") {
            opening = body[..at].to_string();
            body = body[at..].to_string();
        }
    }
    let pieces = std::iter::once(opening).filter(|o| !o.is_empty()).chain(dialup::pieces(&body, baud)).collect::<Vec<String>>().into_iter();
    let slow = stream::unfold((pieces, true), |(mut pieces, first)| async move {
        let piece = pieces.next()?;
        if !first {
            Delay::from(Duration::from_millis(dialup::TICK_MS)).await;
        }
        Some((Ok::<Vec<u8>, Error>(piece.into_bytes()), (pieces, false)))
    });
    // Everything the page said about itself still holds. Only the pacing is new.
    let mut out = Response::from_stream(slow)?.with_headers(headers).with_status(status);
    let h = out.headers_mut();
    // Ask every hop between here and the reader to leave the pacing alone.
    h.set("cache-control", "no-store, no-transform")?;
    h.set("content-encoding", "identity")?;
    h.set("x-accel-buffering", "no")?;
    h.set("x-modem", &format!("{}; about {seconds} s for this page", dialup::connect(baud)))?;
    h.delete("content-length")?;
    Ok(out)
}
