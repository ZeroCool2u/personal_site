//! The guest register: where the building's one guest was last heard and seen.
//!
//! The reasoning lives in `site_core::whereabouts`. This file does the two public lookups
//! (his latest Hacker News comment, his latest Bluesky like), keeps the answer in D1, and
//! refreshes it in the background so that no page ever waits on somebody else's server.

use crate::state;
use serde_json::Value;
use site_core::whereabouts::{self, Sighting};
use site_core::world::SITE;
use std::sync::atomic::{AtomicU64, Ordering};
use worker::*;

const KEY: &str = "whereabouts";
/// How often the register is brought up to date, at most.
const EVERY_MS: u64 = 10 * 60 * 1000;

/// When this isolate last started a refresh.
static LAST_REFRESH_MS: AtomicU64 = AtomicU64::new(0);

async fn get_json(url: &str) -> Result<Value> {
    let mut res = Fetch::Url(Url::parse(url)?).send().await?;
    if res.status_code() != 200 {
        return Err(Error::RustError(format!("{} answered {}", url.split('?').next().unwrap_or(url), res.status_code())));
    }
    res.json::<Value>().await
}

/// His most recent comment: when, which one, and the title of the thread it is in.
/// The title is used once, to guess a room, and is not kept.
async fn last_heard() -> Result<(u64, String, Option<&'static str>)> {
    let url = format!("https://hn.algolia.com/api/v1/search_by_date?tags=comment,author_{}&hitsPerPage=1", SITE.hn_user);
    let v = get_json(&url).await?;
    let hit = v["hits"].get(0).ok_or_else(|| Error::RustError("no comments found".into()))?;
    let at = hit["created_at_i"].as_u64().unwrap_or(0) * 1000;
    let id = hit["objectID"].as_str().unwrap_or_default().to_string();
    let room = whereabouts::room_for(hit["story_title"].as_str().unwrap_or_default());
    Ok((at, id, room))
}

/// When he last liked something. His like records are public in his own repository.
async fn last_seen() -> Result<u64> {
    let doc = get_json(&format!("https://plc.directory/{}", SITE.bluesky_did)).await?;
    let pds = doc["service"]
        .as_array()
        .and_then(|s| s.iter().find(|x| x["id"].as_str().is_some_and(|id| id.ends_with("atproto_pds"))))
        .and_then(|s| s["serviceEndpoint"].as_str())
        .ok_or_else(|| Error::RustError("no data server listed for the account".into()))?
        .to_string();
    let url = format!("{pds}/xrpc/com.atproto.repo.listRecords?repo={}&collection=app.bsky.feed.like&limit=1", SITE.bluesky_did);
    let v = get_json(&url).await?;
    let created = v["records"][0]["value"]["createdAt"].as_str().ok_or_else(|| Error::RustError("no like records found".into()))?;
    let ms = js_sys::Date::parse(created);
    if ms.is_nan() { Err(Error::RustError("unreadable date on the latest like".into())) } else { Ok(ms as u64) }
}

/// Look both things up and write the answer down. A lookup that fails keeps what was
/// known before, so one bad afternoon elsewhere does not empty the register.
pub async fn refresh(env: Env) {
    let mut sighting = read(&env).await.unwrap_or_default();
    match last_heard().await {
        Ok((at, id, room)) => {
            sighting.heard_ms = Some(at);
            sighting.heard_id = Some(id);
            sighting.room = room;
        }
        Err(e) => console_warn!("register: could not read the latest comment: {e}"),
    }
    match last_seen().await {
        Ok(at) => sighting.seen_ms = Some(at),
        Err(e) => console_warn!("register: could not read the latest like: {e}"),
    }
    let body = serde_json::json!({ "room": sighting.room, "heard_ms": sighting.heard_ms, "heard_id": sighting.heard_id, "seen_ms": sighting.seen_ms });
    if let Err(e) = state::put_note(&env, KEY, &body.to_string()).await {
        console_warn!("register: could not be written: {e}");
    }
}

/// What the register says now, if it has ever been written.
pub async fn read(env: &Env) -> Option<Sighting> {
    if !SITE.whereabouts {
        return None;
    }
    let raw = state::get_note(env, KEY).await?;
    let v: Value = serde_json::from_str(&raw).ok()?;
    Some(Sighting {
        // Only a room that is still in the directory is believed.
        room: v["room"].as_str().and_then(site_core::world::room).filter(|r| !r.hidden).map(|r| r.id),
        heard_ms: v["heard_ms"].as_u64(),
        heard_id: v["heard_id"].as_str().map(str::to_string),
        seen_ms: v["seen_ms"].as_u64(),
    })
}

/// Bring the register up to date in the background if it is due. Never awaited by a page.
pub fn keep_current(env: &Env, ctx: &Context) {
    if !SITE.whereabouts || SITE.hn_user.is_empty() {
        return;
    }
    let now = state::now_ms();
    let last = LAST_REFRESH_MS.load(Ordering::Relaxed);
    if now.saturating_sub(last) >= EVERY_MS {
        LAST_REFRESH_MS.store(now, Ordering::Relaxed);
        ctx.wait_until(refresh(env.clone()));
    }
}
