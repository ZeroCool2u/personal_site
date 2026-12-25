//! Fixtures: the parts of the building that are drawn rather than written.
//!
//! The map is a drawing by hand, checked against the directory. The lift diagram and the
//! colophon are generated from the same door graph as every list of doors on the site, so
//! a door added to a room file shows up in the prose, the diagram and the database at once.

use crate::html::escape;
use crate::negotiate::Format;
use crate::world::{self, Room, SITE};

/// The cross-section of the building, drawn as an inline SVG with a link on every room.
pub const MAP_SVG: &str = include_str!("map.svg");
/// The same cross-section for readers without pictures.
pub const MAP_TEXT: &str = include_str!("map.txt");

/// The sign over the door: a vertical hotel blade sign that says THEO, with one tired letter.
pub const SIGN_SVG: &str = include_str!("sign.svg");
/// The same sign for a terminal.
pub const SIGN_TEXT: &str = "  .-----.\n  |  T  |\n  |  H  |\n  |  E  |\n  |  O  |\n  '-----'";

pub const LIFT: &str = "lift";

/// A short code for a floor: `3F`, `2F`, `G`, `B`, `R`.
pub fn floor_code(id: &str) -> &'static str {
    match id {
        "roof" => "R",
        "third" => "3F",
        "second" => "2F",
        "ground" => "G",
        "basement" => "B",
        _ => "?",
    }
}

/// Where the hand of the floor dial points for a floor, in degrees from straight up.
/// The roof has a position on the dial and no number beside it.
pub fn floor_angle(id: &str) -> i32 {
    match id {
        "basement" => -64,
        "ground" => -32,
        "second" => 0,
        "third" => 32,
        "roof" => 64,
        _ => -32,
    }
}

/// How high a floor is, for deciding whether the lift went up or down. Higher is larger.
pub fn floor_height(id: &str) -> i32 {
    floor_angle(id)
}

/// One floor as the lift sees it.
#[derive(Debug)]
pub struct Stop {
    pub code: &'static str,
    pub floor: &'static str,
    /// The room this floor's button opens onto, if the panel has a button for the floor.
    pub button: Option<&'static Room>,
    /// Rooms on this floor from which the lift has been called.
    pub origins: Vec<&'static Room>,
}

/// Every floor the lift touches, top first, read straight off the door graph.
pub fn stops() -> Vec<Stop> {
    let Some(lift) = world::room(LIFT) else { return Vec::new() };
    SITE.floors
        .iter()
        .map(|f| Stop {
            code: floor_code(f.id),
            floor: f.id,
            button: lift.doors.iter().filter_map(|d| world::room(d.to)).find(|r| r.floor == f.id),
            origins: world::ROOMS.iter().filter(|r| r.floor == f.id && r.doors.iter().any(|d| d.to == LIFT)).collect(),
        })
        .filter(|s| s.button.is_some() || !s.origins.is_empty())
        .collect()
}

fn counts(stops: &[Stop]) -> (usize, usize, usize) {
    let buttons = stops.iter().filter(|s| s.button.is_some()).count();
    let origins: usize = stops.iter().map(|s| s.origins.len()).sum();
    let unmatched = stops.iter().filter(|s| s.button.is_none() && !s.origins.is_empty()).count();
    (buttons, origins, unmatched)
}

/// The panel as drawn inside the car: one stop for every button, and nothing else.
pub fn lift_panel_svg() -> String {
    let stops: Vec<Stop> = stops().into_iter().filter(|s| s.button.is_some()).collect();
    let rows = stops.len() as u32;
    let h = 46 + rows * 30 + 14;
    let mut o = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 {h}\" width=\"320\" height=\"{h}\" role=\"img\" aria-labelledby=\"lp-t lp-d\" class=\"lift\">\n\
         <title id=\"lp-t\">The lift panel</title>\n<desc id=\"lp-d\">A lift shaft with {rows} stops, one for each button on the panel. The car is at the ground floor.</desc>\n         <rect x=\"1\" y=\"1\" width=\"318\" height=\"{}\" rx=\"3\" class=\"b\"/>\n<rect x=\"1\" y=\"1\" width=\"318\" height=\"26\" class=\"s\"/>\n\
         <text x=\"12\" y=\"18\" class=\"kb\">LIFT · CAR 01</text>\n<text x=\"308\" y=\"18\" text-anchor=\"end\" class=\"m\">PANEL · {rows} BUTTONS</text>\n",
        h - 2
    );
    if rows > 1 {
        o.push_str(&format!("<line x1=\"34\" y1=\"52\" x2=\"34\" y2=\"{}\" class=\"t\"/>\n", 52 + (rows - 1) * 30));
    }
    for (i, s) in stops.iter().enumerate() {
        let y = 52 + i as u32 * 30;
        let here = s.floor == "ground";
        let room = s.button.map(|r| r.title).unwrap_or("");
        o.push_str(&format!(
            "<circle cx=\"34\" cy=\"{y}\" r=\"{}\" class=\"{}\"/><text x=\"50\" y=\"{ty}\" class=\"{cls}\">{}</text><text x=\"78\" y=\"{ty}\" class=\"{cls}\">{}</text>{}\n",
            if here { "5.5" } else { "4.5" },
            if here { "k" } else { "o" },
            s.code,
            escape(room),
            if here { format!("<text x=\"308\" y=\"{}\" text-anchor=\"end\" class=\"m\">◀ CAR</text>", y + 4) } else { String::new() },
            ty = y + 4,
            cls = if here { "kb" } else { "k" },
        ));
    }
    o.push_str("</svg>");
    o
}

/// The log: every stop the lift has been called from, including any the panel has no button for.
pub fn lift_log_svg() -> String {
    let stops = stops();
    let (buttons, origins, _) = counts(&stops);
    let rows = stops.len() as u32;
    let top = 40;
    let table = top + rows * 30 + 14;
    let h = table + 76;
    let mut o = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 320 {h}\" width=\"320\" height=\"{h}\" role=\"img\" aria-labelledby=\"ll-t ll-d\" class=\"lift\">\n\
         <title id=\"ll-t\">The lift log</title>\n<desc id=\"ll-d\">The same shaft with every recorded origin marked. {buttons} buttons, {origins} origins.</desc>\n         <rect x=\"1\" y=\"1\" width=\"318\" height=\"{}\" rx=\"3\" class=\"b\"/>\n<rect x=\"1\" y=\"1\" width=\"318\" height=\"26\" class=\"s\"/>\n\
         <text x=\"12\" y=\"18\" class=\"kb\">LIFT · CAR 01</text>\n<text x=\"308\" y=\"18\" text-anchor=\"end\" class=\"m\">LOG · {origins} ORIGINS</text>\n",
        h - 2
    );
    let listed: Vec<u32> = stops.iter().enumerate().filter(|(_, s)| s.button.is_some()).map(|(i, _)| top + 12 + i as u32 * 30).collect();
    if let (Some(first), Some(last)) = (listed.first(), listed.last()) {
        o.push_str(&format!("<line x1=\"34\" y1=\"{first}\" x2=\"34\" y2=\"{last}\" class=\"t\"/>\n"));
    }
    for (i, s) in stops.iter().enumerate() {
        let y = top + 12 + i as u32 * 30;
        let names: Vec<&str> = s.origins.iter().map(|r| r.title).collect();
        match s.button {
            Some(room) => {
                let called = if names.is_empty() {
                    "never called".to_string()
                } else if names == [room.title] {
                    "called from here".to_string()
                } else {
                    format!("called from {}", names.join(", "))
                };
                o.push_str(&format!(
                    "<circle cx=\"34\" cy=\"{y}\" r=\"4.5\" class=\"{}\"/><text x=\"50\" y=\"{ty}\" class=\"k\">{}</text><text x=\"78\" y=\"{ty}\" class=\"k\">{}</text><text x=\"78\" y=\"{}\" class=\"m\">{}</text>\n",
                    if names.is_empty() { "o" } else { "k" },
                    s.code,
                    escape(room.title),
                    y + 13,
                    escape(&called),
                    ty = y + 1,
                ));
            }
            None => {
                // No button for this floor: the cable goes on past the last stop.
                let next = y + 30;
                o.push_str(&format!(
                    "<path d=\"M34 {next}C34 {} 56 {} 56 {}V{}\" class=\"sp\"/>\n<rect x=\"50\" y=\"{}\" width=\"12\" height=\"12\" class=\"sq\"/>\n\
                     <text x=\"72\" y=\"{}\" class=\"kb\">{} · {}</text><text x=\"72\" y=\"{}\" class=\"m\">called from here · no button</text>\n\
                     <line x1=\"12\" y1=\"{}\" x2=\"308\" y2=\"{}\" class=\"cn\"/>\n",
                    next - 14,
                    next - 4,
                    y + 12,
                    y + 6,
                    y - 6,
                    y + 1,
                    s.code,
                    escape(&names.join(", ")),
                    y + 13,
                    y + 20,
                    y + 20
                ));
            }
        }
    }
    o.push_str(&format!(
        "<rect x=\"12\" y=\"{table}\" width=\"296\" height=\"64\" rx=\"2\" class=\"s\"/>\n<text x=\"22\" y=\"{}\" class=\"kb\">ROUTING</text>\n\
         <line x1=\"22\" y1=\"{}\" x2=\"298\" y2=\"{}\" class=\"r\"/>\n<text x=\"22\" y=\"{}\" class=\"k\">Buttons (out):  {buttons}</text>\n\
         <text x=\"22\" y=\"{}\" class=\"k\">Origins (in):   {origins}</text>\n</svg>",
        table + 17,
        table + 23,
        table + 23,
        table + 39,
        table + 54
    ));
    o
}

/// The same instrument for a terminal.
pub fn lift_text() -> String {
    let stops = stops();
    let (buttons, origins, _) = counts(&stops);
    let mut o = String::from("LIFT · CAR 01\n");
    for s in &stops {
        let names: Vec<&str> = s.origins.iter().map(|r| r.title).collect();
        let called = if names.is_empty() { "never called".to_string() } else { format!("called from {}", names.join(", ")) };
        match s.button {
            Some(room) => {
                o.push_str(&format!("  {:<3} [{}] {:<12} {called}\n", s.code, if s.floor == "ground" { "o" } else { " " }, room.title))
            }
            None => o.push_str(&format!("  {:<3}  ?  {:<12} {called}, no button\n", s.code, "")),
        }
    }
    o.push_str(&format!("Buttons (out): {buttons}\nOrigins (in):  {origins}\n"));
    o
}

/// What the Wire says about how the site is made. Every number is counted, not typed.
pub fn colophon() -> Vec<(String, String)> {
    let doors: usize = world::ROOMS.iter().map(|r| r.doors.len()).sum();
    let sources: usize = world::ROOMS.iter().map(|r| r.sources.len()).sum();
    let quotations: usize = world::ROOMS.iter().map(|r| r.html.matches("<figure class=\"quote\">").count()).sum();
    vec![
        ("Rooms".into(), format!("{}, of which {} are in the directory", world::ROOMS.len(), world::listed().count())),
        ("Doors".into(), doors.to_string()),
        ("Quotations".into(), format!("{quotations}, each linked to where he said it, typos intact")),
        ("Sources cited".into(), sources.to_string()),
        ("Language".into(), format!("Rust, {}, compiled to WebAssembly", env!("SITE_RUSTC"))),
        ("Served by".into(), "one Cloudflare Worker, with a small D1 database for the flight log and the wall".into()),
        ("In your browser".into(), "one HTML document and one stylesheet. No scripts, no web fonts, no cookies, no analytics".into()),
        ("Type".into(), "Iowan Old Style where the reader has it, because he went to school in Iowa. Otherwise Charter or Georgia".into()),
        ("Formats".into(), "every page as HTML, Markdown, plain text and JSON, from one source file".into()),
        ("To keep".into(), "theo.sqlite, the whole building as one file".into()),
        (
            "Written by".into(),
            "four language models over one long conversation, from his public record. His words are only ever quoted".into(),
        ),
    ]
}

fn fence(text: &str) -> String {
    format!("```text\n{}\n```", text.trim_end())
}

/// A small number as a word, the way the building says numbers.
pub fn number_word(n: usize) -> String {
    const WORDS: [&str; 31] = [
        "no",
        "one",
        "two",
        "three",
        "four",
        "five",
        "six",
        "seven",
        "eight",
        "nine",
        "ten",
        "eleven",
        "twelve",
        "thirteen",
        "fourteen",
        "fifteen",
        "sixteen",
        "seventeen",
        "eighteen",
        "nineteen",
        "twenty",
        "twenty-one",
        "twenty-two",
        "twenty-three",
        "twenty-four",
        "twenty-five",
        "twenty-six",
        "twenty-seven",
        "twenty-eight",
        "twenty-nine",
        "thirty",
    ];
    WORDS.get(n).map(|w| w.to_string()).unwrap_or_else(|| n.to_string())
}

/// The sentence under the map. Both numbers are counted from the building itself: the rooms
/// in the directory, and the rooms in the file a visitor can download. They differ by the
/// room with no door, and the building says so and leaves it there.
pub fn discrepancy(html: bool) -> String {
    let listed = number_word(world::listed().count());
    let on_disk = number_word(world::ROOMS.len());
    let file = if html {
        "<a href=\"/theo.sqlite\">The building on disk</a>".to_string()
    } else {
        "The building on disk, /theo.sqlite,".to_string()
    };
    format!("The directory lists {listed} rooms. {file} contains {on_disk}. Management has been informed.")
}

/// The value of a fixture marker in one format: whether it stands as a block, and its text.
pub fn value(name: &str, format: Format) -> Option<(bool, String)> {
    let html = format == Format::Html;
    Some(match (name, format) {
        ("map", Format::Html) => (
            true,
            format!(
                "<figure class=\"map\">\n{MAP_SVG}\n<figcaption>{} <label class=\"pause\"><input type=\"checkbox\" class=\"still\"> Pause the building</label></figcaption>\n</figure>",
                discrepancy(true)
            ),
        ),
        ("map", Format::Text) => (true, format!("{}\n\n{}", MAP_TEXT.trim_end(), discrepancy(false))),
        ("map", _) => (true, format!("{}\n\n{}", fence(MAP_TEXT), discrepancy(false))),
        ("sign", Format::Html) => (true, format!("<figure class=\"sign\">\n{SIGN_SVG}\n</figure>")),
        ("sign", Format::Text) => (true, SIGN_TEXT.to_string()),
        ("sign", _) => (true, fence(SIGN_TEXT)),
        ("lift", Format::Html) => (
            true,
            format!(
                "<figure class=\"instrument\">\n{}\n<details>\n<summary>Return path</summary>\n{}\n</details>\n<figcaption>Drawn from the same door graph as the two lists above.</figcaption>\n</figure>",
                lift_panel_svg(),
                lift_log_svg()
            ),
        ),
        ("lift", Format::Text) => (true, lift_text().trim_end().to_string()),
        ("lift", _) => (true, fence(&lift_text())),
        ("colophon", _) => {
            let rows = colophon();
            let body = if html {
                let mut o = String::from("<dl class=\"colophon\">\n");
                for (k, v) in &rows {
                    o.push_str(&format!("<dt>{}</dt><dd>{}</dd>\n", escape(k), escape(v)));
                }
                o.push_str("</dl>");
                o
            } else {
                rows.iter().map(|(k, v)| format!("- {k}: {v}.")).collect::<Vec<_>>().join("\n")
            };
            (true, body)
        }
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn the_map_links_to_every_listed_room_and_to_nothing_else() {
        let mut hrefs = BTreeSet::new();
        let mut rest = MAP_SVG;
        while let Some(i) = rest.find("href=\"") {
            let after = &rest[i + 6..];
            let end = after.find('"').unwrap();
            hrefs.insert(after[..end].to_string());
            rest = &after[end..];
        }
        let listed: BTreeSet<String> = world::listed().map(|r| r.path()).collect();
        assert_eq!(hrefs, listed, "the drawing and the directory disagree");
        assert!(!MAP_SVG.contains("/roof"), "the map must not link to the room with no way in");
        assert!(!MAP_SVG.contains("<script"), "a drawing, not a program");
        assert!(!SIGN_SVG.contains("<script") && !SIGN_SVG.contains("href"));
        // The drawings are inlined, so their styles must not reach the rest of the page.
        for (svg, root) in [(MAP_SVG, ".bmap"), (SIGN_SVG, ".nsign")] {
            let css = svg.split("<style>").nth(1).and_then(|s| s.split("</style>").next()).unwrap();
            for line in css.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('@') && !l.starts_with('}')) {
                let selector = line.split('{').next().unwrap();
                let is_keyframe_step = selector.split(',').all(|s| s.trim().ends_with('%') || matches!(s.trim(), "from" | "to"));
                assert!(is_keyframe_step || selector.split(',').all(|s| s.trim().starts_with(root)), "unscoped rule in a drawing: {line}");
            }
        }
        // Anything that moves for more than five seconds needs a way to stop it (WCAG 2.2.2).
        let (_, figure) = value("map", Format::Html).unwrap();
        assert!(figure.contains("class=\"still\"") && figure.contains("Pause the building"));
        assert!(figure.contains("Management has been informed."));
        assert!(crate::html::STYLE.contains(".map:has(.still:checked) .bmap *{animation-play-state:paused!important}"));
        assert!(
            MAP_SVG.starts_with("<svg") && MAP_SVG[..MAP_SVG.find('>').unwrap()].contains("role=\"group\""),
            "sixteen links are not one picture"
        );
        assert!(MAP_SVG.contains("@media (prefers-reduced-motion:no-preference)"));
    }

    #[test]
    fn the_panel_and_the_log_differ_by_exactly_the_hidden_room() {
        let stops = stops();
        let (buttons, origins, unmatched) = counts(&stops);
        assert_eq!(origins, buttons + 1, "the puzzle is one extra origin, no more and no fewer");
        assert_eq!(unmatched, 1);
        let extra: Vec<&str> = stops.iter().filter(|s| s.button.is_none()).flat_map(|s| s.origins.iter().map(|r| r.id)).collect();
        let hidden: Vec<&str> = world::ROOMS.iter().filter(|r| r.hidden).map(|r| r.id).collect();
        assert_eq!(extra, hidden);
        // Every floor with a button can also call the lift, so the only asymmetry is the roof.
        for s in stops.iter().filter(|s| s.button.is_some()) {
            assert!(
                s.origins.iter().any(|r| Some(r.id) == s.button.map(|b| b.id)),
                "{} has a button but its room cannot call the lift",
                s.code
            );
        }
    }

    #[test]
    fn the_diagram_never_links_to_the_hidden_room() {
        for (name, format) in [("lift", Format::Html), ("lift", Format::Markdown), ("lift", Format::Text), ("map", Format::Html)] {
            let (_, v) = value(name, format).unwrap();
            assert!(!v.contains("/roof"), "{name} in {format:?} gives the address away");
        }
        let svg = lift_log_svg();
        assert!(svg.contains("Roof") && svg.contains("no button"), "the log names the origin the panel leaves out");
        assert!(!lift_panel_svg().contains("Roof"), "the panel has no such button");
        // The building counts. It does not draw the conclusion.
        assert!(lift_text().contains("Buttons (out): 4\nOrigins (in):  5"));
        assert!(!lift_text().to_lowercase().contains("asymmetric") && !svg.to_lowercase().contains("asymmetric"));
    }

    #[test]
    fn the_caption_under_the_map_counts_both_ways() {
        let d = discrepancy(false);
        assert_eq!(
            d,
            format!(
                "The directory lists {} rooms. The building on disk, /theo.sqlite, contains {}. Management has been informed.",
                number_word(world::listed().count()),
                number_word(world::ROOMS.len())
            )
        );
        assert_eq!(world::ROOMS.len(), world::listed().count() + 1, "the two counts differ by exactly the room with no door");
        assert!(discrepancy(true).contains("href=\"/theo.sqlite\"") && !discrepancy(true).contains("/roof"));
        assert_eq!((number_word(17), number_word(18), number_word(99)), ("seventeen".into(), "eighteen".into(), "99".into()));
        for format in [Format::Html, Format::Markdown, Format::Text] {
            assert!(value("map", format).unwrap().1.contains("Management has been informed."));
        }
    }

    #[test]
    fn the_colophon_counts_what_is_really_there() {
        let rows = colophon();
        assert!(rows[0].1.starts_with(&world::ROOMS.len().to_string()));
        let (_, md) = value("colophon", Format::Markdown).unwrap();
        assert!(md.starts_with("- Rooms: "));
        assert!(value("nope", Format::Html).is_none());
    }
}
