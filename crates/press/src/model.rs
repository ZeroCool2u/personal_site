//! The shape of the content, as written by a person in `content/`.

use serde::Deserialize;

/// `content/site.toml`
#[derive(Debug, Clone, Deserialize)]
#[allow(clippy::struct_excessive_bools, reason = "independent switches from site.toml, not states of one thing")]
pub struct Site {
    pub name: String,
    pub tagline: String,
    pub base_url: String,
    pub email: String,
    /// While this is true the site says so on every page, asks not to be indexed, and shows
    /// which sentences are still waiting for their author. Set it to false to publish; the
    /// build then refuses to go ahead while any sentence is still waiting.
    #[serde(default)]
    pub draft: bool,
    /// Whether visitors may sign the guestbook.
    #[serde(default)]
    pub guestbook: bool,
    /// Whether a page shows how many others are reading it, and lets planes pass between them.
    #[serde(default)]
    pub presence: bool,
    /// Whether a reader can turn on small sounds for the things they do on a page.
    #[serde(default)]
    pub sound: bool,
    /// Where the files in `content/` can be edited in a browser, without a trailing slash.
    /// The list of passages waiting for the author links each file there. May be empty.
    #[serde(default)]
    pub edit_base: String,
    /// Proof to Google Search Console that the site is its author's, in the two forms the
    /// site this one replaces already offers: the token of a tag in the home page's head,
    /// and the name of a small file at the root. Either may be empty. Both are public by
    /// nature: they only work by being published.
    #[serde(default)]
    pub google_verification: String,
    #[serde(default)]
    pub google_verification_file: String,
    #[serde(default)]
    pub links: Vec<Link>,
    /// The release card at `/site.nfo`, read from `content/site.nfo`. The words are the
    /// author's; the numbers in braces are filled in when it is requested.
    #[serde(default)]
    pub nfo: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Link {
    pub label: String,
    pub url: String,
}

/// The TOML block at the top of `content/pages/*.md`.
#[derive(Debug, Clone, Deserialize)]
pub struct Front {
    pub id: String,
    pub title: String,
    /// One line: what is on this page.
    pub summary: String,
    pub updated: String,
    /// Position in the menu. Lower comes first.
    #[serde(default)]
    pub order: i32,
    /// An unlisted page is left out of the menu, the feed and the sitemap. It still works.
    #[serde(default)]
    pub unlisted: bool,
    /// Name a list here and the page is listed only while that list has something in it.
    #[serde(default)]
    pub listed_when: String,
    /// The HTTP status the page is served with. Nearly always 200; one page has a reason not to be.
    #[serde(default = "ok")]
    pub status: u16,
    /// Things on this page a reader can check for themselves.
    #[serde(default)]
    pub checks: Vec<Check>,
}

fn ok() -> u16 {
    200
}

/// A claim that comes with a way to check it. Only for things where checking is the fun
/// part: a byte count, a header, a status code. Never for biography.
#[derive(Debug, Clone, Deserialize)]
pub struct Check {
    pub claim: String,
    /// What the control that reveals the command says: "Weigh the teapot".
    #[serde(default)]
    pub label: String,
    /// A command to run. `{origin}` becomes the address the visitor used.
    pub run: String,
    /// What the command prints when the claim holds.
    #[serde(default)]
    pub expect: String,
}

/// A list a page can embed with `{{list:id}}`. Lives in `content/lists/*.toml`.
/// Adding a link to the site is adding four lines to one of these.
#[derive(Debug, Clone, Deserialize)]
pub struct List {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub blurb: String,
    /// A dated list is a log: each line leads with its date.
    #[serde(default)]
    pub dated: bool,
    #[serde(default)]
    pub items: Vec<Item>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Item {
    /// What the link says. A line in a log may have no name and be nothing but its note.
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub note: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub date: String,
    /// True while this entry is a suggestion nobody has confirmed. See [`Open`].
    #[serde(default)]
    pub unconfirmed: bool,
    /// Pictures, in order. The note is their caption.
    #[serde(default)]
    pub images: Vec<Image>,
    /// Entries that share a series name also get a page of their own, oldest first.
    #[serde(default)]
    pub series: String,
    /// What was wrong with this entry and what is right. It is printed above the entry,
    /// which stays as it was underneath. Nothing is quietly fixed.
    #[serde(default)]
    pub correction: String,
    /// The day the correction was made.
    #[serde(default)]
    pub corrected: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Image {
    /// A file under `public/static/`, given as its address: `/static/log/name.jpg`.
    pub src: String,
    /// What the picture shows, for anyone who cannot see it.
    pub alt: String,
}

/// A passage somebody else drafted and the author has not confirmed yet. In the content it
/// is a paragraph that begins with `[THEO]` or `[THEO: a note to him]`.
#[derive(Debug, Clone, PartialEq)]
pub struct Open {
    /// The file it is in, relative to `content/`.
    pub file: String,
    pub line: usize,
    /// The editor's note to the author, if there is one. Never shown to visitors.
    pub note: String,
    /// The start of the passage, for finding it.
    pub text: String,
}

/// A page after rendering.
#[derive(Debug, Clone)]
pub struct Page {
    pub front: Front,
    /// The file exactly as it was written, front matter included.
    pub source: String,
    pub markdown: String,
    pub html: String,
    pub text: String,
}

#[derive(Debug, Clone)]
pub struct World {
    pub site: Site,
    pub pages: Vec<Page>,
    pub lists: Vec<List>,
    /// Everything still waiting for the author.
    pub open: Vec<Open>,
}

impl World {
    #[must_use]
    pub fn page(&self, id: &str) -> Option<&Page> {
        self.pages.iter().find(|p| p.front.id == id)
    }

    /// Pages in the menu, in order.
    pub fn listed(&self) -> impl Iterator<Item = &Page> {
        self.pages.iter().filter(|p| !p.front.unlisted)
    }
}
