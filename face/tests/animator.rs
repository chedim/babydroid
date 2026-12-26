//! The animator: Memo's mood file to a pose. Every number of the table is the console player's proposal (assets/poses.json); the blink period and the demo's pace are this app's proposals (README.md).
use babydroid_face::{parse_mood, Face, Poses};

/// a real `mood_file` of the seat (the weights trimmed to a few words)
const MOOD: &str = r#"{"word":"grateful","weights":{"calm":0.2,"happy":0.6,"sad":0.2,"curious":0.01},"dials":{"bright":0.7,"pace":1.0},"paused":false,"at":1798243100}"#;

fn near(a: f64, b: f64) -> bool { (a - b).abs() < 1e-9 }

#[test]
fn a_mood_file_is_read_with_its_word_weights_pause_and_beat() {
    let m = parse_mood(MOOD).unwrap();
    assert_eq!(m.word, "grateful"); assert!(!m.paused); assert!(near(m.at, 1798243100.0)); assert_eq!(m.weights.len(), 4);
    assert!(parse_mood(r#"{"word":"calm","paused":true}"#).unwrap().paused);
    assert!(parse_mood("not json").is_err()); assert!(parse_mood("[1]").is_err());
}

#[test]
fn the_pose_is_the_blend_of_the_three_heaviest_words() {
    let p = Poses::bundled(); let b = p.blend(&parse_mood(MOOD).unwrap());
    // happy .6 (eyes .8, mouth open .3, curve 1.0), calm .2 (.55, 0, .25), sad .2 (.5, 0, -.8); the fourth word (curious .01) is not used
    assert!(near(b.pose.eyes, 0.8 * 0.6 + 0.55 * 0.2 + 0.5 * 0.2), "eyes {}", b.pose.eyes);
    assert!(near(b.pose.curve, 1.0 * 0.6 + 0.25 * 0.2 - 0.8 * 0.2), "curve {}", b.pose.curve);
    assert!(near(b.pose.mopen, 0.3 * 0.6));
    assert!(near(b.blink, 1.0 * 0.6 + 1.0 * 0.2 + 0.5 * 0.2), "blink {}", b.blink);
}

#[test]
fn words_the_table_does_not_know_are_left_out_and_an_empty_blend_is_the_word() {
    let p = Poses::bundled();
    let m = parse_mood(r#"{"word":"happy","weights":{"nonsense":0.9,"happy":0.1}}"#).unwrap(); assert!(near(p.blend(&m).pose.curve, 1.0));
    let m = parse_mood(r#"{"word":"sad","weights":{}}"#).unwrap(); assert!(near(p.blend(&m).pose.curve, -0.8));
    let m = parse_mood(r#"{"word":"zzz"}"#).unwrap(); assert!(near(p.blend(&m).pose.curve, 0.1), "an unknown word is neutral");
}

#[test]
fn the_eyes_close_for_a_blink_and_open_again() {
    let p = Poses::bundled(); let m = parse_mood(r#"{"word":"neutral"}"#).unwrap();   // neutral: eyes .55, blink rate 1.0: a period of 4 s, a blink 0.16 s long at its start
    assert!(near(p.pose_at(Some(&m), 0.05).eyes, 0.0), "blinking at 0.05 s");
    assert!(near(p.pose_at(Some(&m), 1.0).eyes, 0.55), "open at 1 s");
    assert!(near(p.pose_at(Some(&m), 4.05).eyes, 0.0), "the next period blinks again");
}

#[test]
fn the_look_follows_the_moods_mode_and_is_the_same_every_time() {
    let p = Poses::bundled();
    let down = parse_mood(r#"{"word":"bored"}"#).unwrap(); assert!(near(p.pose_at(Some(&down), 1.0).lookv, 0.8));
    let steady = parse_mood(r#"{"word":"calm"}"#).unwrap(); let s = p.pose_at(Some(&steady), 1.0); assert!(near(s.look, 0.0) && near(s.lookv, 0.0));
    let glance = parse_mood(r#"{"word":"curious"}"#).unwrap();
    let (a, b) = (p.pose_at(Some(&glance), 7.3), p.pose_at(Some(&glance), 7.3)); assert!(near(a.look, b.look) && near(a.lookv, b.lookv), "no clock, no randomness: the same input, the same pose");
    assert!(a.look.abs() <= 1.0 && a.lookv.abs() <= 1.0);
}

#[test]
fn with_no_seat_the_demo_goes_through_every_mood_by_itself() {
    let p = Poses::bundled(); let words: Vec<String> = (0..25).map(|k| p.demo_word(k as f64 * 6.0)).collect();
    let mut seen = words.clone(); seen.sort(); seen.dedup(); assert_eq!(seen.len(), 25, "25 moods in 150 s, a new one every 6 s: {words:?}");
    assert_eq!(p.demo_word(150.0), words[0], "and round again");
}

#[test]
fn a_rendered_frame_carries_the_pause_for_the_view_to_dim() {
    let f = Face::new(67, 33).unwrap();
    let r = f.render(Some(&parse_mood(r#"{"word":"calm","paused":true}"#).unwrap()), 1.0); assert!(r.paused); assert_eq!(r.bytes.len(), 67 * 33);
    let r = f.render(Some(&parse_mood(MOOD).unwrap()), 1.0); assert!(!r.paused); assert!(r.bytes.iter().any(|b| b & 0x0f > 4), "the head has bright cells");
    let r = f.render(None, 1.0); assert!(!r.paused, "the demo is not a pause"); assert!(r.bytes.iter().any(|b| b & 0x0f > 4));
}
