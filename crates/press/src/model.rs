//! The shape of the content, as written by a person in `content/`.

use serde::Deserialize;

/// `content/site.toml`
#[derive(Debug, Clone, Deserialize)]
pub struct Site {
    pub name: String,
    pub tagline: String,
    pub base_url: String,
    pub email: String,
    /// His Hacker News account and Bluesky identifier, both public. The building reads his
    /// most recent public activity from them to say where he was last heard and seen.
    #[serde(default)]
    pub hn_user: String,
    #[serde(default)]
    pub bluesky_did: String,
    /// Set this to false and the building stops keeping track of him.
    #[serde(default)]
    pub whereabouts: bool,
    #[serde(default)]
    pub links: Vec<Link>,
    #[serde(default)]
    pub floors: Vec<Floor>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

/// Floors only order and label the rooms; they have no pages of their own.
#[derive(Debug, Clone, Deserialize)]
pub struct Floor {
    pub id: String,
    pub name: String,
}

/// The TOML block at the top of `content/rooms/*.md`.
#[derive(Debug, Clone, Deserialize)]
pub struct Front {
    pub id: String,
    pub title: String,
    pub floor: String,
    /// One line: what is in here.
    pub blurb: String,
    /// One line: what the room does. A room that does nothing does not get built.
    pub does: String,
    pub updated: String,
    #[serde(default)]
    pub order: i32,
    /// A hidden room is left out of the directory and has no doors leading to it.
    #[serde(default)]
    pub hidden: bool,
    #[serde(default)]
    pub doors: Vec<Door>,
    #[serde(default)]
    pub things: Vec<ThingFront>,
    #[serde(default)]
    pub sources: Vec<Source>,
    /// The number on the brass plate, in hotel style. The room with no way in has none.
    #[serde(default)]
    pub number: String,
    /// What the card on the door handle says. Six words at most.
    #[serde(default)]
    pub hanger: String,
    /// Things this room used to say and no longer does. They are printed, struck through,
    /// under the room. Nothing is quietly fixed.
    #[serde(default)]
    pub corrections: Vec<Correction>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Correction {
    pub date: String,
    /// What was said. Shown struck through.
    pub was: String,
    /// What is true.
    pub now: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Door {
    pub to: String,
    pub label: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct ThingFront {
    pub id: String,
    pub name: String,
    pub text: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Source {
    pub label: String,
    pub url: String,
    #[serde(default)]
    pub date: String,
}

/// A list a room can embed with `{{list:id}}`. Lives in `content/lists/*.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct List {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub blurb: String,
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub date: String,
}

/// A question whose answer is somewhere in the building. Answering one is the price of
/// leaving a note in Study Hall. Lives in `content/questions.toml`.
#[derive(Debug, Clone, Deserialize)]
pub struct Question {
    pub id: String,
    pub ask: String,
    /// Any of these, found anywhere in the visitor's answer, counts.
    pub answers: Vec<String>,
    /// The room where the answer can be read.
    pub room: String,
}

#[derive(Debug, Clone, Deserialize, Default)]
pub struct Questions {
    #[serde(default)]
    pub questions: Vec<Question>,
}

/// A room after rendering.
#[derive(Debug, Clone)]
pub struct Room {
    pub front: Front,
    pub markdown: String,
    pub html: String,
    pub text: String,
    pub things: Vec<Thing>,
}

#[derive(Debug, Clone)]
pub struct Thing {
    pub id: String,
    pub name: String,
    pub markdown: String,
    pub html: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct World {
    pub site: Site,
    pub rooms: Vec<Room>,
    pub lists: Vec<List>,
    pub questions: Vec<Question>,
}

impl World {
    pub fn room(&self, id: &str) -> Option<&Room> {
        self.rooms.iter().find(|r| r.front.id == id)
    }
}
