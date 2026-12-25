//! The building: every room, the doors between them, and the things in them.
//!
//! All of it is static data, written by a person in `content/` and compiled in at build time.
//! Nothing in here is computed per request.

#[derive(Debug)]
pub struct Site {
    pub name: &'static str,
    pub tagline: &'static str,
    pub base_url: &'static str,
    pub email: &'static str,
    pub hn_user: &'static str,
    pub bluesky_did: &'static str,
    pub whereabouts: bool,
    pub links: &'static [Link],
    pub floors: &'static [Floor],
}

#[derive(Debug)]
pub struct Link {
    pub label: &'static str,
    pub url: &'static str,
}

#[derive(Debug)]
pub struct Floor {
    pub id: &'static str,
    pub name: &'static str,
}

#[derive(Debug)]
pub struct Room {
    pub id: &'static str,
    pub title: &'static str,
    pub floor: &'static str,
    pub blurb: &'static str,
    pub does: &'static str,
    pub updated: &'static str,
    pub hidden: bool,
    /// The number on the door, and the card hanging from its handle.
    pub number: &'static str,
    pub hanger: &'static str,
    pub markdown: &'static str,
    pub html: &'static str,
    pub text: &'static str,
    pub doors: &'static [Door],
    pub things: &'static [Thing],
    pub sources: &'static [Source],
}

#[derive(Debug)]
pub struct Door {
    pub to: &'static str,
    pub label: &'static str,
}

#[derive(Debug)]
pub struct Thing {
    pub id: &'static str,
    pub name: &'static str,
    pub markdown: &'static str,
    pub html: &'static str,
    pub text: &'static str,
}

#[derive(Debug)]
pub struct Source {
    pub label: &'static str,
    pub url: &'static str,
    pub date: &'static str,
}

/// A question whose answer can be read somewhere in the building.
#[derive(Debug)]
pub struct Question {
    pub id: &'static str,
    pub ask: &'static str,
    pub answers: &'static [&'static str],
    pub room: &'static str,
}

include!(concat!(env!("OUT_DIR"), "/world.rs"));

pub fn question(id: &str) -> Option<&'static Question> {
    QUESTIONS.iter().find(|q| q.id == id)
}

/// The room every visitor starts in.
pub const ENTRANCE: &str = "lobby";

pub fn room(id: &str) -> Option<&'static Room> {
    ROOMS.iter().find(|r| r.id == id)
}

pub fn entrance() -> &'static Room {
    room(ENTRANCE).expect("the press guarantees a lobby")
}

impl Room {
    /// Site-relative address. The lobby lives at `/`.
    pub fn path(&self) -> String {
        if self.id == ENTRANCE { "/".to_string() } else { format!("/{}", self.id) }
    }

    pub fn thing(&self, id: &str) -> Option<&'static Thing> {
        self.things.iter().find(|t| t.id == id)
    }

    pub fn floor_name(&self) -> &'static str {
        SITE.floors.iter().find(|f| f.id == self.floor).map(|f| f.name).unwrap_or(self.floor)
    }
}

/// Rooms listed in the directory: everything except the one with no way in.
pub fn listed() -> impl Iterator<Item = &'static Room> {
    ROOMS.iter().filter(|r| !r.hidden)
}

/// Resolve a site path (already stripped of any format suffix) to a room and, optionally, a thing in it.
pub fn resolve(path: &str) -> Option<(&'static Room, Option<&'static Thing>)> {
    let trimmed = path.trim_matches('/');
    if trimmed.is_empty() {
        return Some((entrance(), None));
    }
    let mut parts = trimmed.splitn(2, '/');
    let room = room(parts.next()?)?;
    match parts.next() {
        None => Some((room, None)),
        Some(thing) => room.thing(thing).map(|t| (room, Some(t))),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn exactly_one_room_has_no_way_in() {
        let destinations: BTreeSet<&str> = ROOMS.iter().flat_map(|r| r.doors.iter().map(|d| d.to)).collect();
        let orphans: Vec<&str> = ROOMS.iter().map(|r| r.id).filter(|id| !destinations.contains(id) && *id != ENTRANCE).collect();
        assert_eq!(orphans.len(), 1, "rooms with no way in: {orphans:?}");
        assert!(room(orphans[0]).unwrap().hidden);
    }

    #[test]
    fn every_door_leads_somewhere() {
        for r in ROOMS {
            assert!(!r.doors.is_empty(), "{} has no way out", r.id);
            for d in r.doors {
                assert!(room(d.to).is_some(), "{} has a door to nowhere: {}", r.id, d.to);
            }
        }
    }

    #[test]
    fn paths_resolve() {
        assert_eq!(resolve("/").unwrap().0.id, ENTRANCE);
        assert_eq!(resolve("").unwrap().0.id, ENTRANCE);
        assert!(resolve("/no-such-room").is_none());
        for r in ROOMS {
            assert_eq!(resolve(&r.path()).unwrap().0.id, r.id);
        }
    }
}
