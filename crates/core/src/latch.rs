//! One bit of memory: two NOR gates, each listening to the other.
//!
//! This is the smallest circuit that remembers anything, simulated the way an event-driven
//! logic simulator does it: every gate takes one unit of time to answer, a signal that
//! nobody has driven yet is unknown (X), and the simulation runs until nothing changes.
//!
//! There is no stored state anywhere. The whole history of the two switches is in the
//! address (`/bit?h=SsRr`), and the bit is worked out again from that history on every
//! request. So an address *is* a bit, and can be sent to somebody.

use crate::html::escape;
use serde_json::{Value, json};
use std::fmt::Write as _;

/// A wire is low, high, or not yet known.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Level {
    Lo,
    Hi,
    X,
}

impl Level {
    #[must_use]
    pub fn digit(self) -> &'static str {
        match self {
            Level::Lo => "0",
            Level::Hi => "1",
            Level::X => "X",
        }
    }
}

fn level(pressed: bool) -> Level {
    if pressed { Level::Hi } else { Level::Lo }
}

/// NOR with three values: any high input makes it low; it is high only when both are
/// known to be low; otherwise nobody can say.
#[must_use]
pub fn nor(a: Level, b: Level) -> Level {
    match (a, b) {
        (Level::Hi, _) | (_, Level::Hi) => Level::Lo,
        (Level::Lo, Level::Lo) => Level::Hi,
        _ => Level::X,
    }
}

/// The longest history an address may carry.
pub const MAX_HISTORY: usize = 64;
/// How many gate delays the simulation watches before deciding a circuit will never settle.
const PATIENCE: usize = 8;

#[derive(Debug, Clone, PartialEq)]
pub struct Latch {
    /// Whether each switch is held down.
    pub set: bool,
    pub reset: bool,
    pub q: Level,
    pub not_q: Level,
}

/// What one move did.
#[derive(Debug, Clone, PartialEq)]
pub struct Step {
    pub event: char,
    /// What happened, in words.
    pub said: &'static str,
    /// The outputs (Q, not-Q) after each gate delay, until they stopped changing.
    pub trace: Vec<(Level, Level)>,
    /// True when the outputs never stopped changing.
    pub flickered: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Run {
    pub history: String,
    pub latch: Latch,
    pub steps: Vec<Step>,
}

impl Latch {
    /// Power on: both switches up, and neither output driven by anything yet.
    #[must_use]
    pub fn new() -> Latch {
        Latch { set: false, reset: false, q: Level::X, not_q: Level::X }
    }

    /// Let the two gates answer each other until nothing changes. Each pass is one gate
    /// delay: both gates read the wires as they were and answer together.
    fn settle(&mut self) -> (Vec<(Level, Level)>, bool) {
        let mut trace = Vec::new();
        for _ in 0..PATIENCE {
            let next = (nor(level(self.reset), self.not_q), nor(level(self.set), self.q));
            if next == (self.q, self.not_q) {
                return (trace, false);
            }
            (self.q, self.not_q) = next;
            trace.push(next);
        }
        // Perfectly matched gates, released at the same instant, chase each other for ever.
        // A real latch falls to one side; which side is not something this model knows.
        (self.q, self.not_q) = (Level::X, Level::X);
        (trace, true)
    }

    fn apply(&mut self, event: char) -> Result<Step, String> {
        let said = match event {
            'S' if !self.set => {
                self.set = true;
                "Pressed Set."
            }
            's' if self.set => {
                self.set = false;
                "Let go of Set."
            }
            'R' if !self.reset => {
                self.reset = true;
                "Pressed Reset."
            }
            'r' if self.reset => {
                self.reset = false;
                "Let go of Reset."
            }
            'B' if self.set && self.reset => {
                self.set = false;
                self.reset = false;
                "Let go of both at the same instant."
            }
            'S' => return Err("Set is already down".into()),
            's' => return Err("Set is not down, so it cannot be let go of".into()),
            'R' => return Err("Reset is already down".into()),
            'r' => return Err("Reset is not down, so it cannot be let go of".into()),
            'B' => return Err("both switches have to be down before both can be let go of".into()),
            other => return Err(format!("{other:?} is not a move; the moves are S, s, R, r and B")),
        };
        let (trace, flickered) = self.settle();
        Ok(Step { event, said, trace, flickered })
    }

    /// The moves that are possible now: what the link says, and the event it adds.
    #[must_use]
    pub fn moves(&self) -> Vec<(&'static str, char)> {
        let mut m = vec![
            if self.set { ("Let go of Set", 's') } else { ("Press Set", 'S') },
            if self.reset { ("Let go of Reset", 'r') } else { ("Press Reset", 'R') },
        ];
        if self.set && self.reset {
            m.push(("Let go of both at the same instant", 'B'));
        }
        m
    }

    #[must_use]
    pub fn lamp(&self) -> &'static str {
        match self.q {
            Level::Hi => "on",
            Level::Lo => "off",
            Level::X => "unknown",
        }
    }
}

impl Default for Latch {
    fn default() -> Self {
        Latch::new()
    }
}

/// Replay a history from power-on. An impossible history is an error that says where.
///
/// # Errors
///
/// Says which move could not have been made, and why: a switch let go that was not held, or a history too long.
pub fn run(history: &str) -> Result<Run, String> {
    if history.chars().count() > MAX_HISTORY {
        return Err(format!("that is more than {MAX_HISTORY} moves, which is enough history for one bit"));
    }
    let mut latch = Latch::new();
    let mut steps = Vec::new();
    for (i, event) in history.chars().enumerate() {
        steps.push(latch.apply(event).map_err(|why| format!("move {} is not possible: {why}", i + 1))?);
    }
    Ok(Run { history: history.to_string(), latch, steps })
}

/// The moves a visitor is offered. An address that already holds all the history it may
/// offers none: the only thing left is to start again.
#[must_use]
pub fn offered(run: &Run) -> Vec<(&'static str, char)> {
    if run.history.chars().count() >= MAX_HISTORY { Vec::new() } else { run.latch.moves() }
}

/// What there is to notice about the present state. This is the point of the page.
#[must_use]
pub fn remark(run: &Run) -> String {
    let l = &run.latch;
    let last_flickered = run.steps.last().is_some_and(|s| s.flickered);
    let mut said = match (l.set, l.reset, l.q) {
        _ if last_flickered => "Both switches were let go at the same instant. In this model both gates take exactly the same time to answer, so each answers the other for ever: on, off, on, off. A real latch can hang in between for a moment and then falls to one side. Which side is not something this model knows, so it says X, for unknown.".to_string(),
        (false, false, Level::X) => "Both switches are up and nothing has been pressed, so nothing has ever told either gate what to say. Whether the lamp is on is unknown. A simulator calls that X.".to_string(),
        (false, false, q) => format!(
            "Both switches are up, exactly as they were at the start. The lamp is {}. Nothing you can see explains why. That is one bit of memory.",
            if q == Level::Hi { "on" } else { "off" }
        ),
        (true, true, _) => "Both switches are down, which a latch is not meant to be asked. Both outputs are low, so for once they agree. Let go of one and the other wins. Let go of both at once and see.".to_string(),
        (true, false, _) => "Set is held down, so the lamp is on. The question is what happens when you let go.".to_string(),
        (false, true, _) => "Reset is held down, so the lamp is off. The question is what happens when you let go.".to_string(),
    };
    if run.history.chars().count() >= MAX_HISTORY {
        _ = write!(said, " That is {MAX_HISTORY} moves, which is all the history one address may hold.");
    }
    said
}

/// The address of a history on `path`. The path may already carry other settings of the
/// visitor's (the clock, the 2001 edition), and the history joins them.
fn link(path: &str, history: &str) -> String {
    if history.is_empty() { path.to_string() } else { format!("{path}{}h={history}", if path.contains('?') { '&' } else { '?' }) }
}

/// The circuit as characters, for a terminal. Each gate is drawn with its own two inputs:
/// one switch, and the other gate's output. That crossing is the whole trick.
#[must_use]
pub fn diagram(l: &Latch) -> String {
    let sw = |down: bool| if down { "down (1)" } else { "up   (0)" };
    format!(
        "  Reset  {r}  ───┐\n\
         \x20                  NOR ───► Q     = {q}   lamp: {lamp}\n\
         \x20 not-Q      ({nq})  ───┘\n\
         \n\
         \x20 Set    {s}  ───┐\n\
         \x20                  NOR ───► not-Q = {nq}\n\
         \x20 Q          ({q})  ───┘\n",
        r = sw(l.reset),
        s = sw(l.set),
        q = l.q.digit(),
        nq = l.not_q.digit(),
        lamp = l.lamp(),
    )
}

fn wire(l: Level) -> &'static str {
    match l {
        Level::Hi => "hi",
        Level::Lo => "lo",
        Level::X => "x",
    }
}

/// The circuit as a drawing. The colour of a wire is its level; the words underneath say
/// the same thing, so the drawing is decoration and is hidden from screen readers.
#[allow(clippy::many_single_char_names, reason = "r, s and q are what the wires are called on any drawing of this circuit")]
fn svg(l: &Latch) -> String {
    let (r, s, q, nq) = (wire(level(l.reset)), wire(level(l.set)), wire(l.q), wire(l.not_q));
    let lamp = match l.q {
        Level::Hi => "lamp on",
        Level::Lo => "lamp",
        Level::X => "lamp unknown",
    };
    let switch = |y: i32, down: bool, name: &str, class: &str| {
        let arm = if down { format!("M70 {y} H104") } else { format!("M70 {y} L102 {}", y - 14) };
        format!(
            "<text x=\"8\" y=\"{}\">{name}</text><circle cx=\"70\" cy=\"{y}\" r=\"3\"/><circle cx=\"104\" cy=\"{y}\" r=\"3\"/><path class=\"{class}\" d=\"{arm}\"/><path class=\"{class}\" d=\"M104 {y} H186\"/>",
            y + 4
        )
    };
    // A NOR gate: a curved back, a pointed front, and a bubble.
    let gate = |y: i32| {
        format!(
            "<path class=\"gate\" d=\"M176 {} Q196 {y} 176 {} Q214 {} 232 {y} Q214 {} 176 {} Z\"/><circle class=\"gate\" cx=\"237\" cy=\"{y}\" r=\"5\"/>",
            y - 22,
            y + 22,
            y + 22,
            y - 22,
            y - 22
        )
    };
    let mut o = String::from("<svg class=\"latch\" viewBox=\"0 0 420 190\" aria-hidden=\"true\" focusable=\"false\">");
    o.push_str(&switch(38, l.reset, "Reset", r));
    o.push_str(&switch(152, l.set, "Set", s));
    // Each output, and the wire that carries it back across to the other gate. The wires
    // are drawn first and run a little way under the gates, so nothing stops short.
    _ = write!(o, "<path class=\"{q}\" d=\"M242 50 H334\"/><path class=\"{q}\" d=\"M270 50 V78 L150 112 V128 H186\"/>");
    _ = write!(o, "<path class=\"{nq}\" d=\"M242 140 H330\"/><path class=\"{nq}\" d=\"M270 140 V112 L150 78 V62 H186\"/>");
    o.push_str(&gate(50));
    o.push_str(&gate(140));
    _ = write!(o, "<circle class=\"{lamp}\" cx=\"352\" cy=\"50\" r=\"18\"/>");
    _ = write!(o, "<text x=\"380\" y=\"55\">Q {}</text><text x=\"340\" y=\"145\">not-Q {}</text>", l.q.digit(), l.not_q.digit());
    o.push_str("</svg>");
    o
}

/// "X,0 → 1,0": the outputs after each gate delay.
fn trace(step: &Step) -> String {
    if step.trace.is_empty() {
        return "nothing changed".to_string();
    }
    let seen: Vec<String> = step.trace.iter().map(|(q, nq)| format!("{},{}", q.digit(), nq.digit())).collect();
    if step.flickered { format!("{} … and never settled", seen.join(" → ")) } else { seen.join(" → ") }
}

fn state_line(l: &Latch) -> String {
    format!(
        "Set is {}. Reset is {}. Q is {} and not-Q is {}. The lamp is {}.",
        if l.set { "down" } else { "up" },
        if l.reset { "down" } else { "up" },
        l.q.digit(),
        l.not_q.digit(),
        l.lamp()
    )
}

/// The playable part of the page, as HTML. `path` is the page's own address and `suffix` is
/// whatever every link on the page has to keep (the 2001 edition, say).
#[must_use]
pub fn html(run: &Run, path: &str) -> String {
    let l = &run.latch;
    let mut o = String::from("<div class=\"bit\">\n");
    o.push_str(&svg(l));
    _ = write!(o, "\n<p class=\"bit-state\">{}</p>\n<p>{}</p>\n<p class=\"moves\">", escape(&state_line(l)), escape(&remark(run)));
    for (label, event) in offered(run) {
        _ = write!(o, "<a class=\"move\" href=\"{}\">{label}</a> ", escape(&link(path, &format!("{}{event}", run.history))));
    }
    if !run.history.is_empty() {
        _ = write!(o, "<a class=\"move quiet\" href=\"{path}\">Start again</a>");
    }
    o.push_str("</p>\n");
    o.push_str(&crate::switchboard::scope(run));
    if !run.steps.is_empty() {
        o.push_str("<details class=\"bit-log\"><summary>What the gates did, one gate delay at a time</summary>\n<ol>\n");
        for s in &run.steps {
            _ = writeln!(o, "<li>{} <code>{}</code></li>", s.said, escape(&trace(s)));
        }
        o.push_str("</ol>\n<p>Each pair is Q, not-Q. X means nobody knows yet.</p>\n</details>\n");
    }
    o.push_str("</div>");
    o
}

/// The playable part of the page for readers of text. `url` builds the address for a history.
pub fn text(run: &Run, url: impl Fn(&str) -> String, markdown: bool) -> String {
    let l = &run.latch;
    let mut o = String::new();
    let (open, close) = if markdown { ("```text\n", "```\n") } else { ("", "") };
    _ = write!(o, "{open}{}{close}\n{}\n\n{}\n\n", diagram(l), state_line(l), remark(run));
    o.push_str(if markdown { "Your move:\n\n" } else { "YOUR MOVE\n" });
    for (label, event) in offered(run) {
        let to = url(&format!("{}{event}", run.history));
        _ = if markdown { writeln!(o, "- [{label}]({to})") } else { writeln!(o, "  * {label}\n      {to}") };
    }
    if !run.history.is_empty() {
        let to = url("");
        _ = if markdown { writeln!(o, "- [Start again]({to})") } else { writeln!(o, "  * Start again\n      {to}") };
    }
    if !run.steps.is_empty() {
        o.push_str(if markdown {
            "\nWhat the gates did, one gate delay at a time (each pair is Q, not-Q):\n\n"
        } else {
            "\nWHAT THE GATES DID (each pair is Q, not-Q)\n"
        });
        for (i, s) in run.steps.iter().enumerate() {
            _ = writeln!(o, "{}{}. {} {}", if markdown { "" } else { "  " }, i + 1, s.said, trace(s));
        }
    }
    o
}

pub fn json(run: &Run, url: impl Fn(&str) -> String) -> Value {
    let l = &run.latch;
    json!({
        "history": run.history,
        "switches": { "set": if l.set { "down" } else { "up" }, "reset": if l.reset { "down" } else { "up" } },
        "q": l.q.digit(),
        "not_q": l.not_q.digit(),
        "lamp": l.lamp(),
        "remark": remark(run),
        "moves": offered(run).iter().map(|(label, event)| json!({ "label": label, "event": event.to_string(), "url": url(&format!("{}{event}", run.history)) })).collect::<Vec<_>>(),
        "start_again": url(""),
        "steps": run.steps.iter().map(|s| json!({
            "event": s.event.to_string(), "said": s.said, "flickered": s.flickered,
            "outputs_after_each_gate_delay": s.trace.iter().map(|(q, nq)| format!("{},{}", q.digit(), nq.digit())).collect::<Vec<_>>(),
        })).collect::<Vec<_>>(),
        "how": "S presses Set, s lets go of it, R presses Reset, r lets go of it, B lets go of both at once. The history is the whole state: nothing is stored on the server.",
    })
}

/// The id of the page the circuit lives on, and the marker that says where.
pub const PAGE: &str = "bit";
const MARKER: &str = "{{live:latch}}";
/// A page may also carry just the lamp: the same circuit, one line tall. Each of its two
/// buttons is a whole press, down and up again, so the switches always spring back.
pub const LAMP_MARKER: &str = "{{live:lamp}}";

/// The lamp's two buttons: what each says and the history it leads to. Empty when the
/// switches are not both up (somebody typed a history by hand) or the address is full.
fn presses(run: &Run) -> Vec<(&'static str, String)> {
    let room = run.history.chars().count() + 2 <= MAX_HISTORY;
    if run.latch.set || run.latch.reset || !room {
        return Vec::new();
    }
    vec![("Set", format!("{}Ss", run.history)), ("Reset", format!("{}Rr", run.history))]
}

fn lamp_says(run: &Run) -> &'static str {
    match run.latch.q {
        Level::Hi => "The lamp is on.",
        Level::Lo => "The lamp is off.",
        // Unknown because nobody has touched it is one thing; unknown because somebody let go
        // of both switches at once and it never stopped changing is another.
        Level::X if run.history.is_empty() => "Nobody has set it yet, so nobody knows what it holds.",
        Level::X if run.steps.iter().any(|step| step.flickered) => "It never settled, so nobody knows what it holds.",
        Level::X => "Nobody knows what it holds.",
    }
}

/// The lamp as HTML. `here` is the page it sits on and `circuit` is the page with the gates.
#[must_use]
pub fn lamp_html(run: &Run, here: &str, circuit: &str) -> String {
    let l = &run.latch;
    let class = match l.q {
        Level::Hi => "lamp on",
        Level::Lo => "lamp",
        Level::X => "lamp unknown",
    };
    let mut o = format!(
        "<p class=\"lamp-line\">{}<svg class=\"lampette\" viewBox=\"0 0 28 28\" aria-hidden=\"true\" focusable=\"false\"><circle class=\"{class}\" cx=\"14\" cy=\"14\" r=\"10\"/></svg> <span>This page has one bit of memory. {}</span> ",
        crate::switchboard::memory(l),
        lamp_says(run)
    );
    for (label, history) in presses(run) {
        _ = write!(o, "<a class=\"move\" href=\"{}\" rel=\"nofollow\">{label}</a> ", escape(&link(here, &history)));
    }
    if !run.history.is_empty() {
        _ = write!(o, "<a class=\"move quiet\" href=\"{}\">Start again</a> ", escape(here));
    }
    _ = write!(o, "<a class=\"move quiet\" href=\"{}\">How</a></p>", escape(&link(circuit, &run.history)));
    o
}

/// The lamp for readers of text. `here` and `circuit` build the address of a history on
/// this page and on the page with the gates.
pub fn lamp_text(run: &Run, here: impl Fn(&str) -> String, circuit: impl Fn(&str) -> String, markdown: bool) -> String {
    let mut links: Vec<(String, String)> = presses(run).into_iter().map(|(label, history)| (label.to_string(), here(&history))).collect();
    if !run.history.is_empty() {
        links.push(("Start again".to_string(), here("")));
    }
    links.push(("How".to_string(), circuit(&run.history)));
    let links: Vec<String> =
        links.into_iter().map(|(label, to)| if markdown { format!("[{label}]({to})") } else { format!("{label} <{to}>") }).collect();
    format!("This page has one bit of memory. {} {}", lamp_says(run), links.join(if markdown { " · " } else { ", " }))
}

/// What a history came to: the circuit, or why that history cannot have happened.
///
/// # Panics
///
/// Never: an empty history can always be played.
#[must_use]
pub fn play(history: &str) -> (Run, Option<String>) {
    match run(history) {
        Ok(run) => (run, None),
        Err(why) => (run("").expect("an empty history is always possible"), Some(why)),
    }
}

/// Put the circuit where the page's marker is, in the page's own format. `url` builds the
/// address of a history in that format; in HTML the links are relative to `path`.
pub fn place(
    body: &str,
    format: crate::negotiate::Format,
    run: &Run,
    problem: Option<&str>,
    path: &str,
    url: impl Fn(&str) -> String,
) -> String {
    use crate::negotiate::Format;
    let sorry = |plain: bool| match problem {
        Some(why) if plain => format!("That history never happened: {why}. So here is the circuit as it wakes up.\n\n"),
        Some(why) => {
            format!("<p class=\"bit-state\">That history never happened: {}. So here is the circuit as it wakes up.</p>\n", escape(why))
        }
        None => String::new(),
    };
    match format {
        Format::Html => body.replacen(&format!("<p>{MARKER}</p>"), &format!("{}{}", sorry(false), html(run, path)), 1),
        Format::Markdown => body.replacen(MARKER, &format!("{}{}", sorry(true), text(run, url, true).trim_end()), 1),
        Format::Text => body.replacen(MARKER, &format!("{}{}", sorry(true), text(run, url, false).trim_end()), 1),
        Format::Json => body.to_string(),
    }
}

/// Where the wire hangs in a page's source.
pub const WIRE_MARKER: &str = "{{live:wire}}";

/// The same text for a rendering that is read and not drawn: under the lamp, the one line
/// `under_lamp` (the way up, which a program can take as well as anybody); and where the wire
/// hangs, `at_wire`, which is the ring on it as that reader can have it. A body without a
/// lamp or without a wire keeps that part as it was.
#[must_use]
pub fn with_city(body: &str, under_lamp: &str, at_wire: &str) -> String {
    body.replacen(LAMP_MARKER, &format!("{LAMP_MARKER}\n\n{under_lamp}"), 1).replacen(WIRE_MARKER, at_wire, 1)
}

/// Put the lamp where a page's lamp marker is. `here` and `circuit` build addresses for a
/// history on this page and on the page with the gates, in the page's own format; in HTML
/// they are given the bare paths.
pub fn place_lamp(
    body: &str,
    format: crate::negotiate::Format,
    run: &Run,
    path: &str,
    here: impl Fn(&str) -> String,
    circuit: impl Fn(&str) -> String,
) -> String {
    use crate::negotiate::Format;
    match format {
        Format::Html => body.replacen(&format!("<p>{LAMP_MARKER}</p>"), &lamp_html(run, path, &format!("/{PAGE}")), 1),
        Format::Markdown => body.replacen(LAMP_MARKER, &lamp_text(run, here, circuit, true), 1),
        Format::Text => body.replacen(LAMP_MARKER, &lamp_text(run, here, circuit, false), 1),
        Format::Json => body.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lamp_does_not_say_nobody_set_a_bit_that_somebody_left_unsettled() {
        let says = |history: &str| lamp_text(&play(history).0, |_| String::new(), |_| String::new(), false);
        assert!(says("").contains("Nobody has set it yet"));
        assert!(says("Ss").contains("The lamp is on.") && says("Rr").contains("The lamp is off."));
        // Both switches let go at once: somebody did set it, and it did not settle.
        let unsettled = says("SRB");
        assert!(unsettled.contains("It never settled") && !unsettled.contains("Nobody has set it yet"), "{unsettled}");
    }

    #[test]
    fn a_reader_of_text_gets_the_way_up_under_the_lamp_and_the_ring_where_the_wire_hangs() {
        let body = format!("# Home\n\n{LAMP_MARKER}\n\nAbout.\n\n{WIRE_MARKER}\n\nMore.\n");
        let told = with_city(&body, "A way up.", "A ring.");
        // The way up is one line under the lamp; the ring stands where the wire hangs, with
        // a blank line on either side of it.
        assert!(told.contains(&format!("{LAMP_MARKER}\n\nA way up.\n\nAbout.\n\nA ring.\n\nMore.")), "{told}");
        assert!(told.find("A way up.") < told.find("A ring."));
        assert_eq!(with_city("no lamp here", "A way up.", "A ring."), "no lamp here");
    }

    #[test]
    fn a_history_joins_whatever_else_is_in_the_address() {
        assert_eq!(link("/", "Ss"), "/?h=Ss");
        assert_eq!(link("/?clock=1.5", "Ss"), "/?clock=1.5&h=Ss");
        assert_eq!(link("/bit?theme=2001&clock=2.0", ""), "/bit?theme=2001&clock=2.0");
    }
    use Level::{Hi, Lo, X};

    fn outputs(history: &str) -> (Level, Level) {
        let r = run(history).unwrap();
        (r.latch.q, r.latch.not_q)
    }

    #[test]
    fn nor_knows_what_it_cannot_know() {
        assert_eq!((nor(Lo, Lo), nor(Lo, Hi), nor(Hi, Lo), nor(Hi, Hi)), (Hi, Lo, Lo, Lo));
        assert_eq!((nor(X, Hi), nor(Hi, X)), (Lo, Lo), "one high input is enough");
        assert_eq!((nor(X, Lo), nor(Lo, X), nor(X, X)), (X, X, X));
    }

    #[test]
    fn it_wakes_up_not_knowing_and_one_press_tells_it() {
        assert_eq!(outputs(""), (X, X));
        assert_eq!(outputs("S"), (Hi, Lo));
        assert_eq!(outputs("R"), (Lo, Hi));
        // Set takes two gate delays from unknown: first not-Q falls, then Q rises.
        assert_eq!(run("S").unwrap().steps[0].trace, vec![(X, Lo), (Hi, Lo)]);
    }

    #[test]
    fn it_remembers_which_switch_was_pressed_last() {
        // The same switch positions, opposite answers. That is the whole trick.
        assert_eq!(outputs("Ss"), (Hi, Lo));
        assert_eq!(outputs("Rr"), (Lo, Hi));
        assert_eq!(outputs("SsRr"), (Lo, Hi));
        assert_eq!(outputs("SsRrSs"), (Hi, Lo));
        for h in ["Ss", "Rr", "SsRrSs"] {
            let r = run(h).unwrap();
            assert!(!r.latch.set && !r.latch.reset);
            assert!(remark(&r).contains("one bit of memory"), "{h}");
            assert!(r.steps.last().unwrap().trace.is_empty(), "letting go changes nothing: that is the memory");
        }
        // Pressing the switch it already agrees with changes nothing either.
        assert_eq!(run("SsS").unwrap().steps[2].trace.len(), 0);
    }

    #[test]
    fn both_down_is_the_state_you_are_not_meant_to_ask_for() {
        assert_eq!(outputs("SR"), (Lo, Lo));
        assert_eq!(outputs("RS"), (Lo, Lo));
        // Let go of one and the other wins.
        assert_eq!(outputs("SRs"), (Lo, Hi));
        assert_eq!(outputs("SRr"), (Hi, Lo));
    }

    #[test]
    fn letting_go_of_both_at_once_never_settles() {
        let r = run("SRB").unwrap();
        let last = r.steps.last().unwrap();
        assert!(last.flickered);
        assert_eq!(&last.trace[..4], &[(Hi, Hi), (Lo, Lo), (Hi, Hi), (Lo, Lo)], "each gate answers the other, for ever");
        assert_eq!((r.latch.q, r.latch.not_q), (X, X), "and the model admits it does not know how that ends");
        assert!(remark(&r).contains("falls to one side") && remark(&r).contains("In this model"));
        assert_eq!(r.latch.lamp(), "unknown");
        // It can be told again afterwards.
        assert_eq!(outputs("SRBS"), (Hi, Lo));
    }

    #[test]
    fn impossible_histories_say_where_they_went_wrong() {
        assert!(run("SS").unwrap_err().contains("move 2") && run("SS").unwrap_err().contains("already down"));
        assert!(run("s").unwrap_err().contains("move 1"));
        assert!(run("SB").unwrap_err().contains("both switches"));
        assert!(run("Sx").unwrap_err().contains("not a move"));
        assert!(run(&"Ss".repeat(40)).unwrap_err().contains("enough history"));
        // An address that is full offers no more moves, only a fresh start.
        let full = run(&"Ss".repeat(32)).unwrap();
        assert!(offered(&full).is_empty() && !full.latch.moves().is_empty());
        assert!(remark(&full).contains("all the history one address may hold"));
        assert!(html(&full, "/bit").contains("Start again") && !html(&full, "/bit").contains("Press Set"));
    }

    #[test]
    fn every_move_offered_is_a_move_that_works() {
        // Walk every history up to six moves long using only the moves on offer.
        let mut frontier = vec![String::new()];
        for _ in 0..6 {
            let mut next = Vec::new();
            for h in &frontier {
                let r = run(h).unwrap();
                for (_, event) in r.latch.moves() {
                    let longer = format!("{h}{event}");
                    assert!(run(&longer).is_ok(), "{longer}");
                    next.push(longer);
                }
            }
            frontier = next;
        }
        assert!(frontier.len() > 64);
        // Pressing in one order and letting go in the other gives opposite answers: what it
        // remembers is which switch was let go of last, not which was pressed last.
        assert_eq!((outputs("SRrs"), outputs("SRsr")), ((Hi, Lo), (Lo, Hi)));
    }

    #[test]
    fn every_rendering_says_the_same_thing_and_links_to_the_next_move() {
        let r = run("Ss").unwrap();
        let h = html(&r, "/bit");
        assert!(h.contains("href=\"/bit?h=SsS\"") && h.contains("href=\"/bit?h=SsR\"") && h.contains("href=\"/bit\">Start again"));
        assert!(h.contains("The lamp is on.") && h.contains("class=\"lamp on\"") && h.contains("aria-hidden=\"true\""));
        assert!(!h.contains("Let go of both"));
        let url = |hist: &str| {
            if hist.is_empty() { "https://example.test/bit.md".to_string() } else { format!("https://example.test/bit.md?h={hist}") }
        };
        let md = text(&r, url, true);
        assert!(md.contains("[Press Reset](https://example.test/bit.md?h=SsR)") && md.contains("Q     = 1   lamp: on"));
        // The drawing shows each gate fed by the other's output, and never joins the two outputs.
        let d = diagram(&r.latch);
        assert!(d.contains("not-Q      (0)  ───┘") && d.contains("Q          (1)  ───┘") && !d.contains('┬') && !d.contains('┴'));
        assert!(text(&run("SR").unwrap(), url, false).contains("Let go of both at the same instant"));
        let j = json(&r, url);
        assert_eq!((j["q"].as_str(), j["lamp"].as_str(), j["moves"].as_array().map(Vec::len)), (Some("1"), Some("on"), Some(2)));
        assert!(html(&run("").unwrap(), "/bit").contains("lamp unknown") && !html(&run("").unwrap(), "/bit").contains("Start again"));
        assert!(diagram(&r.latch).lines().all(|l| l.chars().count() <= 72));
    }

    #[test]
    fn the_lamp_is_the_same_circuit_one_line_tall() {
        use crate::negotiate::Format;
        let fresh = run("").unwrap();
        let h = lamp_html(&fresh, "/", "/bit");
        assert!(
            h.contains("href=\"/?h=Ss\"") && h.contains("href=\"/?h=Rr\"") && h.contains("href=\"/bit\">How") && h.contains("lamp unknown")
        );
        assert!(!h.contains("Start again"));
        // A whole press each time: the switches spring back and the lamp remembers.
        let set = run("Ss").unwrap();
        let h = lamp_html(&set, "/", "/bit");
        assert!(
            h.contains("The lamp is on.")
                && h.contains("href=\"/?h=SsRr\"")
                && h.contains("href=\"/bit?h=Ss\">How")
                && h.contains("Start again")
        );
        assert!(lamp_html(&run("SsRr").unwrap(), "/", "/bit").contains("The lamp is off."));
        // A history typed by hand that leaves a switch down gets no buttons, only the way out.
        assert!(!lamp_html(&run("S").unwrap(), "/", "/bit").contains(">Set<"));
        // And a full address offers only a fresh start.
        assert!(presses(&run(&"Ss".repeat(32)).unwrap()).is_empty() && presses(&run(&"Ss".repeat(31)).unwrap()).len() == 2);
        let md =
            place_lamp("Hello.\n\n{{live:lamp}}\n\nBye.", Format::Markdown, &set, "/", |h| format!("home?h={h}"), |h| format!("bit?h={h}"));
        assert_eq!(
            md,
            "Hello.\n\nThis page has one bit of memory. The lamp is on. [Set](home?h=SsSs) · [Reset](home?h=SsRr) · [Start again](home?h=) · [How](bit?h=Ss)\n\nBye."
        );
        let page = place_lamp("<p>{{live:lamp}}</p>", Format::Html, &set, "/", ToString::to_string, ToString::to_string);
        assert!(page.starts_with("<p class=\"lamp-line\">") && !page.contains("{{live:lamp}}"));
    }

    #[test]
    fn the_circuit_goes_where_the_page_says_and_an_impossible_history_is_explained() {
        use crate::negotiate::Format;
        let (r, problem) = play("Ss");
        assert!(problem.is_none());
        let page = place("<p>Before.</p>\n<p>{{live:latch}}</p>\n<p>After.</p>", Format::Html, &r, None, "/bit", ToString::to_string);
        assert!(page.contains("<div class=\"bit\">") && !page.contains("{{live:latch}}") && page.contains("<p>After.</p>"));
        let (fresh, problem) = play("SS");
        assert_eq!(fresh.history, "");
        let md = place("Before.\n\n{{live:latch}}\n\nAfter.", Format::Markdown, &fresh, problem.as_deref(), "/bit", |h| format!("u?h={h}"));
        assert!(
            md.contains("That history never happened: move 2 is not possible")
                && md.contains("[Press Set](u?h=S)")
                && md.ends_with("After.")
        );
        // The page that carries the circuit exists and has the marker in every rendering.
        if let Some(p) = crate::world::page(PAGE) {
            assert!(
                p.html.contains("<p>{{live:latch}}</p>") && p.markdown.contains(MARKER) && p.text.contains(MARKER),
                "the bit page lost its marker"
            );
        }
    }
}
