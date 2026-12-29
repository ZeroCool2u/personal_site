//! Turn a checked [`World`] into Rust source: static data compiled into the Worker.

use crate::model::World;
use std::fmt::Write;

fn lit(s: &str) -> String {
    format!("{s:?}")
}

#[must_use]
pub fn rust(world: &World) -> String {
    let mut o = String::new();
    let s = &world.site;
    writeln!(o, "// Generated from content/ by the press. Do not edit.").unwrap();
    writeln!(
        o,
        "pub static SITE: Site = Site {{ name: {}, tagline: {}, base_url: {}, email: {}, draft: {}, guestbook: {}, presence: {}, sound: {}, edit_base: {}, google_verification: {}, google_verification_file: {}, waiting: {}, nfo: {}, links: &[{}] }};",
        lit(&s.name),
        lit(&s.tagline),
        lit(&s.base_url),
        lit(&s.email),
        s.draft,
        s.guestbook,
        s.presence,
        s.sound,
        lit(&s.edit_base),
        lit(&s.google_verification),
        lit(&s.google_verification_file),
        world.open.len(),
        lit(&s.nfo),
        s.links.iter().map(|l| format!("Link {{ label: {}, url: {} }}", lit(&l.label), lit(&l.url))).collect::<Vec<_>>().join(", "),
    )
    .unwrap();
    writeln!(o, "pub static PAGES: &[Page] = &[").unwrap();
    for p in &world.pages {
        let f = &p.front;
        writeln!(o, "    Page {{").unwrap();
        writeln!(
            o,
            "        id: {}, title: {}, summary: {}, updated: {}, unlisted: {}, status: {},",
            lit(&f.id),
            lit(&f.title),
            lit(&f.summary),
            lit(&f.updated),
            f.unlisted,
            f.status
        )
        .unwrap();
        writeln!(o, "        source: {},", lit(&p.source)).unwrap();
        writeln!(o, "        markdown: {},", lit(&p.markdown)).unwrap();
        writeln!(o, "        html: {},", lit(&p.html)).unwrap();
        writeln!(o, "        text: {},", lit(&p.text)).unwrap();
        writeln!(
            o,
            "        checks: &[{}],",
            f.checks
                .iter()
                .map(|c| format!(
                    "Check {{ claim: {}, label: {}, run: {}, expect: {} }}",
                    lit(&c.claim),
                    lit(&c.label),
                    lit(&c.run),
                    lit(&c.expect)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        )
        .unwrap();
        writeln!(o, "    }},").unwrap();
    }
    writeln!(o, "];").unwrap();
    writeln!(o, "pub static LISTS: &[List] = &[").unwrap();
    for l in &world.lists {
        writeln!(
            o,
            "    List {{ id: {}, title: {}, items: &[{}] }},",
            lit(&l.id),
            lit(&l.title),
            l.items
                .iter()
                .map(|i| format!(
                    "Item {{ name: {}, note: {}, url: {}, date: {}, unconfirmed: {} }}",
                    lit(&i.name),
                    lit(&i.note),
                    lit(&i.url),
                    lit(&i.date),
                    i.unconfirmed
                ))
                .collect::<Vec<_>>()
                .join(", ")
        )
        .unwrap();
    }
    writeln!(o, "];").unwrap();
    writeln!(o, "pub static WAITING: &[Waiting] = &[").unwrap();
    for w in &world.open {
        writeln!(o, "    Waiting {{ file: {}, line: {}, note: {}, text: {} }},", lit(&w.file), w.line, lit(&w.note), lit(&w.text)).unwrap();
    }
    writeln!(o, "];").unwrap();
    o
}
