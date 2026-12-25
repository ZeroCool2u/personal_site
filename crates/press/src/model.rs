//! The shape of the content, as written by a person in `content/`.

use serde::Deserialize;

/// `content/site.toml`
#[derive(Debug, Clone, Deserialize)]
pub struct Site {
    pub name: String,
    pub tagline: String,
    pub base_url: String,
    pub email: String,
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
}

impl World {
    pub fn room(&self, id: &str) -> Option<&Room> {
        self.rooms.iter().find(|r| r.front.id == id)
    }
}
