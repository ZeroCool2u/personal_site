//! Turn a checked [`World`] into Rust source: static data compiled into the Worker.

use crate::model::*;
use std::fmt::Write;

fn lit(s: &str) -> String {
    format!("{s:?}")
}

pub fn rust(world: &World) -> String {
    let mut o = String::new();
    let s = &world.site;
    writeln!(o, "// Generated from content/ by the press. Do not edit.").unwrap();
    writeln!(
        o,
        "pub static SITE: Site = Site {{ name: {}, tagline: {}, base_url: {}, email: {}, hn_user: {}, bluesky_did: {}, whereabouts: {}, links: &[{}], floors: &[{}] }};",
        lit(&s.name),
        lit(&s.tagline),
        lit(&s.base_url),
        lit(&s.email),
        lit(&s.hn_user),
        lit(&s.bluesky_did),
        s.whereabouts,
        s.links.iter().map(|l| format!("Link {{ label: {}, url: {} }}", lit(&l.label), lit(&l.url))).collect::<Vec<_>>().join(", "),
        s.floors.iter().map(|f| format!("Floor {{ id: {}, name: {} }}", lit(&f.id), lit(&f.name))).collect::<Vec<_>>().join(", "),
    )
    .unwrap();
    writeln!(o, "pub static ROOMS: &[Room] = &[").unwrap();
    for r in &world.rooms {
        let f = &r.front;
        writeln!(o, "    Room {{").unwrap();
        writeln!(
            o,
            "        id: {}, title: {}, floor: {}, blurb: {}, does: {}, updated: {}, hidden: {}, number: {}, hanger: {},",
            lit(&f.id),
            lit(&f.title),
            lit(&f.floor),
            lit(&f.blurb),
            lit(&f.does),
            lit(&f.updated),
            f.hidden,
            lit(&f.number),
            lit(&f.hanger)
        )
        .unwrap();
        writeln!(o, "        markdown: {},", lit(&r.markdown)).unwrap();
        writeln!(o, "        html: {},", lit(&r.html)).unwrap();
        writeln!(o, "        text: {},", lit(&r.text)).unwrap();
        writeln!(
            o,
            "        doors: &[{}],",
            f.doors.iter().map(|d| format!("Door {{ to: {}, label: {} }}", lit(&d.to), lit(&d.label))).collect::<Vec<_>>().join(", ")
        )
        .unwrap();
        writeln!(
            o,
            "        things: &[{}],",
            r.things
                .iter()
                .map(|t| format!(
                    "Thing {{ id: {}, name: {}, markdown: {}, html: {}, text: {} }}",
                    lit(&t.id),
                    lit(&t.name),
                    lit(&t.markdown),
                    lit(&t.html),
                    lit(&t.text)
                ))
                .collect::<Vec<_>>()
                .join(", ")
        )
        .unwrap();
        writeln!(
            o,
            "        sources: &[{}],",
            f.sources
                .iter()
                .map(|x| format!("Source {{ label: {}, url: {}, date: {} }}", lit(&x.label), lit(&x.url), lit(&x.date)))
                .collect::<Vec<_>>()
                .join(", ")
        )
        .unwrap();
        writeln!(o, "    }},").unwrap();
    }
    writeln!(o, "];").unwrap();
    writeln!(o, "pub static QUESTIONS: &[Question] = &[").unwrap();
    for q in &world.questions {
        writeln!(
            o,
            "    Question {{ id: {}, ask: {}, answers: &[{}], room: {} }},",
            lit(&q.id),
            lit(&q.ask),
            q.answers.iter().map(|a| lit(a)).collect::<Vec<_>>().join(", "),
            lit(&q.room)
        )
        .unwrap();
    }
    writeln!(o, "];").unwrap();
    o
}
