//! Parity tests proving `relay_core` reproduces `export/receiver/` (`inputs.mjs`, `page.js`,
//! `model.js`, `tlm3_wasm.wasm`) on real locked weights across questions and page states.

use relay_core::{Clock, DEFAULT_QUESTION, Fog, Lamp, PageState, Relay, Soap};
use std::path::PathBuf;

fn load_locked_bundle() -> Relay {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../receiver");
    Relay::load(
        &std::fs::read(dir.join("relay.tlm3")).expect("read ../receiver/relay.tlm3"),
        &std::fs::read(dir.join("vocab.json")).expect("read ../receiver/vocab.json"),
        &std::fs::read(dir.join("oov_map.json")).expect("read ../receiver/oov_map.json"),
        &std::fs::read(dir.join("utterances.json")).expect("read ../receiver/utterances.json"),
    )
    .expect("load locked Relay bundle")
}

struct Golden {
    q: &'static str,
    state: PageState,
    prefix: &'static [u16],
    top5_ids: [usize; 5],
    top1_meaning: &'static str,
    top1_media: &'static str,
    top1_logit: f32,
    top1_prob: f64,
}

const GOLDENS: &[Golden] = &[
    Golden {
        q: DEFAULT_QUESTION,
        state: PageState { lamp: Lamp::Unknown, fog: Fog::Clear, soap: Soap::Off, clock: Clock::Stock },
        prefix: &[1, 18, 19, 22, 24, 4, 225, 391, 427, 12, 5],
        top5_ids: [111, 33, 108, 4, 62],
        top1_meaning: "We are still here.",
        top1_media: "theboard_72164.m4a",
        top1_logit: 7.620_448_6,
        top1_prob: 0.774_527_107_214_404_5,
    },
    Golden {
        q: "Can you hear me?",
        state: PageState { lamp: Lamp::Unknown, fog: Fog::Clear, soap: Soap::Off, clock: Clock::Stock },
        prefix: &[1, 18, 19, 22, 24, 4, 88, 509, 201, 266, 12, 5],
        top5_ids: [42, 83, 4, 81, 113],
        top1_meaning: "It is getting through.",
        top1_media: "theboard_50311.m4a",
        top1_logit: -0.892_843_7,
        top1_prob: 0.312_088_013_520_512_8,
    },
    Golden {
        q: "Tell me a secret.",
        state: PageState { lamp: Lamp::On, fog: Fog::Heavy, soap: Soap::On, clock: Clock::Hot },
        prefix: &[1, 17, 21, 23, 26, 4, 422, 266, 27, 366, 10, 5],
        top5_ids: [34, 62, 98, 3, 77],
        top1_meaning: "Keep this between us.",
        top1_media: "theboard_49765.m4a",
        top1_logit: 4.736_564,
        top1_prob: 0.708_379_921_968_192_1,
    },
    Golden {
        q: "Hello!",
        state: PageState { lamp: Lamp::Off, fog: Fog::Clear, soap: Soap::On, clock: Clock::Stock },
        prefix: &[1, 16, 19, 22, 24, 4, 206, 13, 5],
        top5_ids: [4, 101, 52, 18, 30],
        top1_meaning: "We hear you. Welcome.",
        top1_media: "theboard_15632.m4a",
        top1_logit: 7.495_829,
        top1_prob: 0.751_613_636_534_858_4,
    },
    Golden {
        q: "Don\u{2019}t stop! I\u{2019}m overclocking the CPU.",
        state: PageState { lamp: Lamp::On, fog: Fog::Low, soap: Soap::Off, clock: Clock::Hot },
        prefix: &[1, 17, 20, 22, 26, 4, 128, 288, 410, 13, 218, 44, 98, 426, 98, 10, 5],
        top5_ids: [30, 33, 4, 42, 67],
        top1_meaning: "Stop!",
        top1_media: "theboard_49756.m4a",
        top1_logit: 3.609_796_5,
        top1_prob: 0.465_302_403_204_988_4,
    },
    Golden {
        q: "<LAMP_ON><REPLY> stopped running bigger",
        state: PageState { lamp: Lamp::Unknown, fog: Fog::Clear, soap: Soap::Off, clock: Clock::Stock },
        prefix: &[1, 18, 19, 22, 24, 4, 7, 231, 296, 8, 7, 48, 8, 411, 355, 69, 5],
        top5_ids: [114, 32, 61, 117, 94],
        top1_meaning: "They answered.",
        top1_media: "theboard_72170.m4a",
        top1_logit: 7.396_642_7,
        top1_prob: 0.238_042_759_280_962_66,
    },
    Golden {
        q: "",
        state: PageState { lamp: Lamp::Unknown, fog: Fog::Clear, soap: Soap::Off, clock: Clock::Stock },
        prefix: &[1, 18, 19, 22, 24, 4, 5],
        top5_ids: [111, 96, 20, 64, 15],
        top1_meaning: "We are still here.",
        top1_media: "theboard_72164.m4a",
        top1_logit: -14.489_784,
        top1_prob: 0.118_253_003_498_688_82,
    },
];

#[test]
fn locked_bundle_metadata_and_golden_browser_parity() {
    let relay = load_locked_bundle();
    let info = relay.info();
    assert_eq!(info.params, 590_088);
    assert_eq!(info.n_lines, 121);
    assert_eq!(info.flags, 14);
    assert_eq!(info.enc, [1, 2, 1]);
    assert_eq!(relay.recordings().len(), 121);

    let mut ws = relay.workspace();
    for g in GOLDENS {
        assert_eq!(relay.encode_prompt(g.q, g.state), g.prefix, "prefix for {:?}", g.q);
        let a = relay.ask_with(g.q, g.state, 5, &mut ws).unwrap();
        let b = relay.ask(g.q, g.state, 5).unwrap();
        assert_eq!(a, b, "cached vs fresh workspace must be identical");
        let got_ids: Vec<usize> = a.iter().map(|r| r.id).collect();
        assert_eq!(got_ids, g.top5_ids, "top5 ids for {:?}", g.q);
        assert_eq!(a[0].meaning, g.top1_meaning);
        assert_eq!(a[0].media, g.top1_media);
        assert_eq!(usize::from(a[0].channel), a[0].id + 1);
        assert!((a[0].logit - g.top1_logit).abs() < 1e-4, "logit diff for {:?}", g.q);
        assert!((a[0].prob - g.top1_prob).abs() < 1e-5, "prob diff for {:?}", g.q);
    }

    // Full 121-way distribution sums to 1.0 and responds to page state changes.
    let full = relay.ask_with("Hello!", PageState { lamp: Lamp::Off, fog: Fog::Heavy, soap: Soap::On, clock: Clock::Warm }, 121, &mut ws).unwrap();
    assert_eq!(full.len(), 121);
    let sum: f64 = full.iter().map(|r| r.prob).sum();
    assert!((sum - 1.0).abs() < 1e-10, "sum={sum}");
    // With soap + heavy fog, "Hello!" shifts from 75.2% Welcome to 31.2% Welcome + 15.4% Stop!
    assert_eq!(full[0].id, 4);
    assert_eq!(full[1].id, 30);
}

#[test]
fn unicode_special_lowercasing_matches_js() {
    let relay = load_locked_bundle();
    // U+0130 ('İ' -> "i\u{0307}") and U+212A ('K' -> 'k') match JS String.prototype.toLowerCase().
    let p_kelvin = relay.encode_prompt("\u{212A}eep", PageState::default());
    let p_ascii = relay.encode_prompt("keep", PageState::default());
    assert_eq!(p_kelvin, p_ascii);
    let p_dotted = relay.encode_prompt("\u{0130}s", PageState::default());
    // "i\u{0307}s" splits on non-ASCII \u{0307} into "i" (218) and "s" (<UNK> = 6), matching JS!
    assert_eq!(p_dotted, vec![1, 18, 19, 22, 24, 4, 218, 6, 5]);
}

#[test]
fn trim_boundaries_and_home_send() {
    use relay_core::submitted_question;
    let m = load_locked_bundle();
    let prefix = |q: &str| m.encode_prompt(q, PageState::default());
    assert_eq!(prefix("\u{feff}\nHello!"), prefix("Hello!"));
    assert_eq!(prefix("\u{85}\nHello!"), [1, 18, 19, 22, 24, 4, 15, 206, 13, 5]);
    assert_eq!(submitted_question("\u{feff}"), DEFAULT_QUESTION);
    assert_eq!(submitted_question("\u{85}"), "\u{85}");
    let faces = "😀".repeat(100);
    assert_eq!(submitted_question(&format!("{faces}Hello!")), faces);
    assert_eq!(submitted_question(&format!("{}😀", "a".repeat(199))), format!("{}\u{fffd}", "a".repeat(199)));
    // Split surrogate after a trailing newline must keep the newline token (15), matching JS.
    let trailing_nl = submitted_question(&format!("{}\n😀", "a".repeat(198)));
    assert_eq!(trailing_nl, format!("{}\n\u{fffd}", "a".repeat(198)));
    assert_eq!(prefix(&trailing_nl), [1, 18, 19, 22, 24, 4, 6, 15, 5]);
}

#[test]
fn rejects_mismatched_media_stem() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../receiver");
    let w = std::fs::read(dir.join("relay.tlm3")).unwrap();
    let v = std::fs::read(dir.join("vocab.json")).unwrap();
    let o = std::fs::read(dir.join("oov_map.json")).unwrap();
    let u = std::fs::read_to_string(dir.join("utterances.json")).unwrap();
    let bad = u.replacen("theboard_11902.m4a", "theboard_15632.m4a", 1);
    assert_ne!(bad, u);
    assert!(Relay::load(&w, &v, &o, bad.as_bytes()).is_err());
}
