//! The animator: Memo's mood file to a pose. `poses.json` is the console player's POSES table (word -> eyes, brow raise, brow tilt, mouth curve, mouth open, look mode, blink rate), every number a proposal of that player;
//! the blend of the three heaviest words is the player's `mood_read`. The look and the blink are deterministic functions of the time (no clock and no random here: the same input, the same pose), which is the one part of
//! this crate that is not the console's own code: the player draws its glances at random. Behaviour in Rust and not in c1f is a deviation, README.md open decision 2.
use graphlink_face::Pose;
use serde_json::Value;
use std::collections::BTreeMap;

/// what the seat says of its mood: `Face:main.mood_file`
#[derive(Clone, Debug)]
pub struct Mood { pub word: String, pub weights: Vec<(String, f64)>, pub paused: bool, pub at: f64, pub pace: f64 }

/// A mood file read; an error says why it is not one. A missing field is the neutral default (the console's player reads it the same way).
pub fn parse_mood(text: &str) -> Result<Mood, String> {
    let v: Value = serde_json::from_str(text).map_err(|e| format!("mood: {e}"))?;
    let o = v.as_object().ok_or("mood: not an object")?;
    let weights = o.get("weights").and_then(Value::as_object).map(|w| w.iter().filter_map(|(k, x)| x.as_f64().map(|x| (k.clone(), x))).collect()).unwrap_or_default();
    let pace = o.get("dials").and_then(|d| d.get("pace")).and_then(Value::as_f64).unwrap_or(1.0).clamp(0.2, 3.0);
    Ok(Mood { word: o.get("word").and_then(Value::as_str).unwrap_or("neutral").to_string(), weights, paused: o.get("paused") == Some(&Value::Bool(true)), at: o.get("at").and_then(Value::as_f64).unwrap_or(0.0), pace })
}

struct Entry { eyes: f64, browr: f64, brows: f64, curve: f64, mopen: f64, mode: String, blink: f64 }
pub struct Poses { words: BTreeMap<String, Entry> }
/// the blend of a mood: the pose with no look, the look mode of the heaviest word and the blink rate
pub struct Blend { pub pose: Pose, pub mode: String, pub blink: f64 }

/// the length of a blink in seconds (the console's MOOD_BLINK) and the seconds between blinks at blink rate 1 (a proposal of this app: the console's are random)
const BLINK_S: f64 = 0.16;
const BLINK_PERIOD_S: f64 = 4.0;
/// the seconds the demo stays on one mood (a proposal)
const DEMO_STEP_S: f64 = 6.0;

impl Poses {
    pub fn parse(json: &str) -> Result<Poses, String> {
        let v: Value = serde_json::from_str(json).map_err(|e| format!("poses: {e}"))?;
        let mut words = BTreeMap::new();
        for (k, a) in v.as_object().ok_or("poses: not an object")? {
            let a = a.as_array().filter(|a| a.len() == 7).ok_or_else(|| format!("poses: {k}: seven values"))?;
            let n = |i: usize| a[i].as_f64().ok_or_else(|| format!("poses: {k}: value {i} is not a number"));
            words.insert(k.clone(), Entry { eyes: n(0)?, browr: n(1)?, brows: n(2)?, curve: n(3)?, mopen: n(4)?, mode: a[5].as_str().ok_or_else(|| format!("poses: {k}: no look mode"))?.to_string(), blink: n(6)? });
        }
        if !words.contains_key("neutral") { return Err("poses: no neutral".into()); }
        Ok(Poses { words })
    }
    pub fn bundled() -> Poses { Poses::parse(include_str!("../assets/poses.json")).expect("the bundled poses.json") }

    pub fn blend(&self, m: &Mood) -> Blend {
        let mut w: Vec<(&str, f64)> = m.weights.iter().filter(|(k, v)| *v > 0.0 && self.words.contains_key(k)).map(|(k, v)| (k.as_str(), *v)).collect();
        let word = if self.words.contains_key(&m.word) { m.word.as_str() } else { "neutral" };
        if w.is_empty() { w.push((word, 1.0)); }
        w.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap()); w.truncate(3);
        let tot: f64 = w.iter().map(|(_, v)| v).sum();
        let at = |f: &dyn Fn(&Entry) -> f64| w.iter().map(|(k, v)| f(&self.words[*k]) * v).sum::<f64>() / tot;
        let pose = Pose { eyes: at(&|e| e.eyes), look: 0.0, lookv: 0.0, browr: at(&|e| e.browr), brows: at(&|e| e.brows), curve: at(&|e| e.curve), mopen: at(&|e| e.mopen), cross: 0.0 };
        Blend { pose, mode: self.words[w[0].0].mode.clone(), blink: at(&|e| e.blink) }
    }

    /// the mood the demo shows at `t` seconds: every word in turn, in the alphabet's order
    pub fn demo_word(&self, t: f64) -> String { let k = (t.max(0.0) / DEMO_STEP_S) as usize % self.words.len(); self.words.keys().nth(k).unwrap().clone() }

    /// the pose at `t` seconds: the blend, the look of its mode, the blink; with no mood, the demo
    pub fn pose_at(&self, m: Option<&Mood>, t: f64) -> Pose {
        let demo;
        let m = match m { Some(m) => m, None => { demo = Mood { word: self.demo_word(t), weights: vec![], paused: false, at: 0.0, pace: 1.0 }; &demo } };
        let b = self.blend(m); let mut p = b.pose;
        let (l, lv) = look(&b.mode, t, m.pace); p.look = l; p.lookv = lv;
        let period = BLINK_PERIOD_S / b.blink.max(0.1);
        if t.rem_euclid(period) < BLINK_S { p.eyes = 0.0; }
        p
    }
}

/// where the eyes look, by the mood's mode (the console's `mood_look`; its random glances are a hash of the segment here)
fn look(mode: &str, t: f64, pace: f64) -> (f64, f64) {
    match mode {
        "glance" | "fast" => {
            let seg = (if mode == "glance" { 2.1 } else { 0.7 }) / pace; let k = (t.max(0.0) / seg) as u64;
            let h = |n: u64| { let mut x = k.wrapping_mul(0x9E37_79B9_7F4A_7C15).wrapping_add(n.wrapping_mul(0xBF58_476D_1CE4_E5B9)); x ^= x >> 30; x = x.wrapping_mul(0x94D0_49BB_1331_11EB); x ^= x >> 27; (x >> 11) as f64 / (1u64 << 53) as f64 };
            (h(1) * 2.0 - 1.0, (h(2) * 2.0 - 1.0) * 0.3)
        }
        "scan" => ((t * pace * 2.1).sin(), 0.0),
        "down" => (0.3 * (t * pace * 0.5).sin(), 0.8),
        "up" => (0.3 * (t * pace * 0.5).sin(), -0.7),
        "drift" => (0.4 * (t * pace * 0.8).sin(), 0.0),
        "away" => (-0.8, 0.5),
        _ => (0.0, 0.0),
    }
}
