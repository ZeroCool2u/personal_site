//! The rules the content has to obey before anything is built.
//!
//! These are the site's invariants. If one fails, the build fails; nothing half-right ships.

use crate::model::World;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The one room every visitor starts in.
pub const ENTRANCE: &str = "lobby";

pub fn check(world: &World) -> Vec<String> {
    let mut problems = Vec::new();
    let ids: BTreeSet<&str> = world.rooms.iter().map(|r| r.front.id.as_str()).collect();

    if ids.len() != world.rooms.len() {
        problems.push("two rooms share an id".to_string());
    }
    if !ids.contains(ENTRANCE) {
        problems.push(format!("there is no room with id {ENTRANCE:?}"));
    }

    let mut inbound: BTreeMap<&str, usize> = ids.iter().map(|id| (*id, 0)).collect();
    for room in &world.rooms {
        let f = &room.front;
        let ok_id = !f.id.is_empty() && f.id.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-');
        if !ok_id {
            problems.push(format!("room id {:?} must be lowercase letters, digits and hyphens", f.id));
        }
        if !world.site.floors.iter().any(|fl| fl.id == f.floor) {
            problems.push(format!("{}: floor {:?} is not listed in site.toml", f.id, f.floor));
        }
        for (what, value) in [("title", &f.title), ("blurb", &f.blurb), ("does", &f.does), ("updated", &f.updated)] {
            if value.trim().is_empty() {
                problems.push(format!("{}: {what} is empty", f.id));
            }
        }
        if f.doors.is_empty() {
            problems.push(format!("{}: a room with no way out is a trap, and there are no traps here", f.id));
        }
        for door in &f.doors {
            if !ids.contains(door.to.as_str()) {
                problems.push(format!("{}: a door leads to {:?}, which does not exist", f.id, door.to));
            } else if door.to == f.id {
                problems.push(format!("{}: a door leads back into the same room", f.id));
            } else {
                *inbound.entry(door.to.as_str()).or_default() += 1;
            }
            if door.label.trim().is_empty() {
                problems.push(format!("{}: the door to {:?} has no label", f.id, door.to));
            }
        }
        let mut thing_ids = BTreeSet::new();
        for thing in &room.things {
            if !thing_ids.insert(thing.id.as_str()) {
                problems.push(format!("{}: two things share the id {:?}", f.id, thing.id));
            }
        }
        for source in &f.sources {
            if !source.url.starts_with("https://") {
                problems.push(format!("{}: source {:?} is not an https link", f.id, source.label));
            }
        }
        if room.markdown.trim().is_empty() {
            problems.push(format!("{}: the room is empty", f.id));
        }
    }

    // Exactly one room has no way in, and it is the hidden one.
    let orphans: Vec<&str> = inbound.iter().filter(|(id, n)| **n == 0 && **id != ENTRANCE).map(|(id, _)| *id).collect();
    let hidden: Vec<&str> = world.rooms.iter().filter(|r| r.front.hidden).map(|r| r.front.id.as_str()).collect();
    if hidden.len() != 1 {
        problems.push(format!("exactly one room should be hidden; found {}: {hidden:?}", hidden.len()));
    }
    if orphans != hidden {
        problems.push(format!("the rooms with no way in ({orphans:?}) should be exactly the hidden room ({hidden:?})"));
    }

    // Everything else can be reached on foot from the entrance.
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    let mut queue: VecDeque<&str> = VecDeque::from([ENTRANCE]);
    while let Some(id) = queue.pop_front() {
        if !seen.insert(id) {
            continue;
        }
        if let Some(room) = world.room(id) {
            for door in &room.front.doors {
                queue.push_back(door.to.as_str());
            }
        }
    }
    for room in &world.rooms {
        if !room.front.hidden && !seen.contains(room.front.id.as_str()) {
            problems.push(format!("{}: cannot be reached from the lobby", room.front.id));
        }
    }
    // From every room, the hidden one included, there is a way back to the lobby.
    for room in &world.rooms {
        let mut seen_back: BTreeSet<&str> = BTreeSet::new();
        let mut queue: VecDeque<&str> = VecDeque::from([room.front.id.as_str()]);
        let mut home = false;
        while let Some(id) = queue.pop_front() {
            if id == ENTRANCE {
                home = true;
                break;
            }
            if !seen_back.insert(id) {
                continue;
            }
            if let Some(r) = world.room(id) {
                for door in &r.front.doors {
                    queue.push_back(door.to.as_str());
                }
            }
        }
        if !home {
            problems.push(format!("{}: there is no way back to the lobby from here", room.front.id));
        }
    }
    // The words obey the house rules.
    for room in &world.rooms {
        problems.extend(crate::voice::check(&room.markdown, &room.front.id));
        problems.extend(crate::voice::check(&room.front.blurb, &format!("{} (blurb)", room.front.id)));
        problems.extend(crate::voice::check(&room.front.does, &format!("{} (does)", room.front.id)));
        problems.extend(crate::voice::check(&room.front.hanger, &format!("{} (hanger)", room.front.id)));
        // Every door in the directory has a plate and a card. The door that was never cut has neither number.
        let f = &room.front;
        if f.hidden && !f.number.is_empty() {
            problems.push(format!("{}: the room with no way in has no number on its door", f.id));
        }
        if !f.hidden && (f.number.is_empty() || f.hanger.is_empty()) {
            problems.push(format!("{}: a listed room needs a number and a door hanger", f.id));
        }
        if f.hanger.split_whitespace().count() > 6 {
            problems.push(format!("{}: a door hanger holds six words at most: {:?}", f.id, f.hanger));
        }
        for thing in &room.things {
            problems.extend(crate::voice::check(&thing.markdown, &format!("{}/{}", room.front.id, thing.id)));
        }
    }
    // Every question can be answered by reading the room it names.
    let mut question_ids = BTreeSet::new();
    for q in &world.questions {
        if !question_ids.insert(q.id.as_str()) {
            problems.push(format!("question {:?} appears twice", q.id));
        }
        if q.answers.iter().all(|a| a.trim().is_empty()) {
            problems.push(format!("question {:?} has no accepted answer", q.id));
        }
        match world.room(&q.room) {
            None => problems.push(format!("question {:?} points at a room that does not exist: {:?}", q.id, q.room)),
            Some(room) => {
                let mut haystack = room.text.to_lowercase();
                for t in &room.things {
                    haystack.push_str(&t.text.to_lowercase());
                }
                if !q.answers.iter().any(|a| !a.trim().is_empty() && haystack.contains(&a.to_lowercase())) {
                    problems.push(format!(
                        "question {:?}: none of its answers can be read in the {} room, so nobody could answer it fairly",
                        q.id, q.room
                    ));
                }
            }
        }
    }
    // Every room says where its facts come from.
    for room in &world.rooms {
        if room.front.sources.is_empty() {
            problems.push(format!("{}: no sources; every room is credited to at least one", room.front.id));
        }
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::*;

    fn room(id: &str, hidden: bool, doors: &[&str]) -> Room {
        Room {
            front: Front {
                id: id.into(),
                title: id.into(),
                floor: "g".into(),
                blurb: "b".into(),
                does: "d".into(),
                updated: "2026-12-25".into(),
                order: 0,
                hidden,
                doors: doors.iter().map(|d| Door { to: (*d).into(), label: "door".into() }).collect(),
                things: vec![],
                sources: vec![Source { label: "s".into(), url: "https://example.test".into(), date: String::new() }],
                number: if hidden { String::new() } else { "101".into() },
                hanger: "Knock twice.".into(),
                corrections: vec![],
            },
            markdown: "x".into(),
            html: "x".into(),
            text: "x".into(),
            things: vec![],
        }
    }

    fn world(rooms: Vec<Room>) -> World {
        World {
            site: Site {
                name: "n".into(),
                tagline: "t".into(),
                base_url: "https://example.test".into(),
                email: "e".into(),
                hn_user: String::new(),
                bluesky_did: String::new(),
                whereabouts: false,
                links: vec![],
                floors: vec![Floor { id: "g".into(), name: "G".into() }],
            },
            rooms,
            lists: vec![],
            questions: vec![],
        }
    }

    #[test]
    fn every_listed_door_has_a_plate_and_a_short_card() {
        let mut w = world(vec![room("lobby", false, &["a"]), room("a", false, &["lobby"]), room("roof", true, &["lobby"])]);
        w.rooms[1].front.number.clear();
        assert!(check(&w).iter().any(|p| p.contains("needs a number")));
        w.rooms[1].front.number = "102".into();
        w.rooms[1].front.hanger = "one two three four five six seven".into();
        assert!(check(&w).iter().any(|p| p.contains("six words")));
        w.rooms[1].front.hanger = "Knock.".into();
        w.rooms[2].front.number = "401".into();
        assert!(check(&w).iter().any(|p| p.contains("no number on its door")));
    }

    #[test]
    fn a_sound_building_passes() {
        let w = world(vec![room("lobby", false, &["lift"]), room("lift", false, &["lobby"]), room("roof", true, &["lift"])]);
        assert_eq!(check(&w), Vec::<String>::new());
    }

    #[test]
    fn a_door_into_the_hidden_room_is_caught() {
        let w = world(vec![room("lobby", false, &["roof"]), room("roof", true, &["lobby"])]);
        assert!(check(&w).iter().any(|p| p.contains("no way in")), "{:?}", check(&w));
    }

    #[test]
    fn an_accidental_orphan_is_caught() {
        let w = world(vec![
            room("lobby", false, &["lift"]),
            room("lift", false, &["lobby"]),
            room("roof", true, &["lift"]),
            room("attic", false, &["lobby"]),
        ]);
        let problems = check(&w);
        assert!(problems.iter().any(|p| p.contains("attic")), "{problems:?}");
    }

    #[test]
    fn dangling_doors_dead_ends_and_missing_credits_are_caught() {
        let mut cellar = room("cellar", false, &[]);
        cellar.front.sources.clear();
        let w = world(vec![room("lobby", false, &["cellar", "nowhere"]), cellar, room("roof", true, &["lobby"])]);
        let problems = check(&w);
        assert!(problems.iter().any(|p| p.contains("does not exist")));
        assert!(problems.iter().any(|p| p.contains("no way out")));
        assert!(problems.iter().any(|p| p.contains("no sources")));
        assert!(problems.iter().any(|p| p.contains("no way back")));
    }
}
