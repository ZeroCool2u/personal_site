//! Fill the `{{live:...}}` markers in a rendered page with facts known only now.

use crate::{Visit, desk, state};
use site_core::doc::{Doc, Link};
use site_core::html::escape;
use site_core::negotiate::Format;
use site_core::{live, world};
use std::collections::HashMap;
use worker::Env;

fn fragment(doc: &Doc, format: Format, v: &Visit) -> String {
    match format {
        Format::Html => doc.html_fragment(&v.ctx),
        Format::Text => doc.text_fragment(&v.ctx),
        _ => doc.markdown_fragment(&v.ctx),
    }
}

fn inline(text: String, format: Format) -> String {
    if format == Format::Html { escape(&text) } else { text }
}

pub async fn fill(body: &str, format: Format, v: &Visit, env: &Env) -> String {
    if !body.contains("{{live:") {
        return body.to_string();
    }
    let now = state::now_ms();
    // Where the building believes its one guest is. See `guest_register`.
    let sighting =
        if body.contains("{{live:whereabouts}}") || body.contains("{{live:map}}") { crate::guest_register::read(env).await } else { None };
    // (is a block, value)
    let mut values: HashMap<&'static str, (bool, String)> = HashMap::new();

    if body.contains("{{live:swimmer}}") {
        let board = live::scoreboard(now);
        let shown = match format {
            Format::Html => format!("<pre class=\"docket\"><code>{}</code></pre>", escape(&board)),
            Format::Markdown => format!("```text\n{board}\n```"),
            _ => board,
        };
        values.insert("swimmer", (true, shown));
    }
    if body.contains("{{live:wave}}") {
        let sentence = match state::waves(env, None, 1).await {
            Some(latest) => desk::wave_sentence(latest.first(), now),
            None => "The flight log is downstairs being rebound, so the last wave cannot be read just now.".to_string(),
        };
        values.insert("wave", (false, inline(sentence, format)));
    }
    if body.contains("{{live:wave-desk}}") {
        values.insert("wave-desk", (true, fragment(&desk::wave_desk(Doc::new("", "/hangar/wave")), format, v)));
    }
    if body.contains("{{live:wall}}") {
        let read = state::cells(env, None, 5).await;
        let mut doc = Doc::new("", "/study-hall/wall");
        match &read {
            None => doc = doc.para("The wall is downstairs being rebound and cannot be read just now. Nothing on it has been lost."),
            Some(cells) if cells.is_empty() => doc = doc.para("The wall is empty. The first cell is still free."),
            Some(_) => {}
        }
        let cells = read.unwrap_or_default();
        for c in &cells {
            doc = desk::cell_block(doc, c);
        }
        doc = doc.links(vec![
            Link::new("The whole wall", "/study-hall/wall", "every note, newest first"),
            Link::new("Leave a note", "/study-hall/question", "it starts with a question about the building"),
        ]);
        values.insert("wall", (true, fragment(&doc, format, v)));
    }
    if body.contains("{{live:download}}") {
        let bytes = crate::files::offline_bytes().map(|b| format!("{b} bytes")).unwrap_or_else(|| "one file".to_string());
        values.insert("download", (false, inline(format!("{bytes}, {} rooms", world::ROOMS.len()), format)));
    }

    for name in ["map", "lift", "colophon", "sign"] {
        if body.contains(&format!("{{{{live:{name}}}}}")) {
            if let Some((block, mut value)) = site_core::fixtures::value(name, format) {
                // On the drawing, a light is on in the room he was last heard from, and on the
                // balcony if he was seen there within the last day.
                if name == "map" && format == Format::Html {
                    let mut lit: Vec<String> = Vec::new();
                    if let Some(room) = sighting.as_ref().and_then(|s| s.room).and_then(world::room) {
                        lit.push(format!(".bmap a[href=\"{}\"]:not(:hover):not(:focus) .win", room.path()));
                    }
                    if sighting.as_ref().and_then(|s| s.seen_ms).is_some_and(|at| now.saturating_sub(at) < 86_400_000) {
                        lit.push(".bmap a[href=\"/balcony\"]:not(:hover):not(:focus) .win".to_string());
                    }
                    if !lit.is_empty() {
                        value = value.replacen("<figcaption>", &format!("<style>{}{{fill:var(--amber);fill-opacity:.28;stroke:var(--amber);stroke-width:1.4}}</style>\n<figcaption>", lit.join(",")), 1);
                    }
                }
                values.insert(name, (block, value));
            }
        }
    }

    if body.contains("{{live:whereabouts}}") {
        let text = if !world::SITE.whereabouts {
            String::new()
        } else {
            let link = |label: &str, path: &str| match format {
                Format::Html => format!("<a href=\"{}\">{}</a>", escape(path), escape(label)),
                Format::Text => format!("{label} <{}>", v.ctx.url(path, format)),
                _ => format!("[{label}]({})", v.ctx.url(path, format)),
            };
            site_core::whereabouts::sentences(&sighting.clone().unwrap_or_default(), now, &link)
        };
        values.insert("whereabouts", (false, text));
    }
    if body.contains("{{live:heart}}") {
        let doc = crate::fun::heart_blocks(Doc::new("", "/balcony/heart"), state::hearts(env).await);
        values.insert("heart", (true, fragment(&doc, format, v)));
    }
    // Incident 206. Both passages stay blank unless the visitor arrives holding the ticket.
    let pre = |text: String| {
        if format == Format::Html {
            format!("<pre class=\"docket\"><code>{}</code></pre>", escape(&text))
        } else if format == Format::Markdown {
            format!("```text\n{text}\n```")
        } else {
            text
        }
    };
    if body.contains("{{live:docket}}") {
        let docket = site_core::hunt::docket(v.query.get("ticket").map(String::as_str), v.query.get("sender").map(String::as_str));
        values.insert("docket", (true, docket.map(pre).unwrap_or_default()));
    }
    if body.contains("{{live:incident}}") {
        let report = site_core::hunt::report(v.query.get("ticket").map(String::as_str));
        values.insert("incident", (true, report.map(pre).unwrap_or_default()));
    }

    let mut out = body.to_string();
    if format == Format::Html {
        for (name, (block, value)) in &values {
            if *block {
                out = out.replace(&format!("<p>{{{{live:{name}}}}}</p>"), value);
            }
        }
    }
    live::fill(&out, |name| values.get(name).map(|(_, value)| value.clone()))
}
