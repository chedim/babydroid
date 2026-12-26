//! The head lies wholly inside the canvas (rows 1 to rows - 4: row 0 is the status bar, row rows - 3 the subtitle) and is centered in it, across and down, on any screen the app meets; a turn of the phone keeps what the face shows (README.md, "The grid and the look" and "Turning the phone").
use babydroid_face::{parse_mood, Screen};
use graphlink_face::Pose;

const SCREENS: [(usize, usize); 5] = [(67, 73), (146, 33), (60, 40), (80, 50), (48, 30)];     // the Fossibot upright and turned, and three more
fn pose(eyes: f64, curve: f64, mopen: f64) -> Pose { Pose { eyes, look: 0.0, lookv: 0.0, browr: 0.0, brows: 0.0, curve, mopen, cross: 0.0 } }
/// (first column, first row, last column, last row) of the cells that are not blank
fn bbox(bytes: &[u8], cols: usize) -> (usize, usize, usize, usize) {
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for (k, b) in bytes.iter().enumerate() { if b & 0x0f != 0 { let (x, y) = (k % cols, k / cols); x0 = x0.min(x); x1 = x1.max(x); y0 = y0.min(y); y1 = y1.max(y); } }
    (x0, y0, x1, y1)
}
fn centered(s: &Screen) {
    let (cols, rows) = (s.cols(), s.rows()); let (x0, y0, x1, y1) = bbox(&s.render_pose(&pose(0.55, 0.1, 0.0)), cols);
    let (hx, hy) = ((x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0); let (cx, cy) = ((cols - 1) as f64 / 2.0, (1 + rows - 4) as f64 / 2.0);   // the canvas: columns 0.., rows 1..=rows-4
    assert!((hx - cx).abs() <= 1.0, "{cols}x{rows}: the head's middle column {hx} is not the canvas's {cx}");
    assert!((hy - cy).abs() <= 1.0, "{cols}x{rows}: the head's middle row {hy} is not the canvas's {cy}");
}

#[test]
fn the_head_is_inside_the_canvas_for_every_pose_on_every_screen() {
    for (cols, rows) in SCREENS {
        let s = Screen::new(cols, rows).unwrap();
        for p in [pose(0.55, 0.1, 0.0), pose(0.0, 0.1, 0.0), pose(1.0, 1.0, 0.9), pose(0.5, -0.8, 0.0)] {
            let b = s.render_pose(&p); assert_eq!(b.len(), cols * rows);
            let (x0, y0, x1, y1) = bbox(&b, cols);
            assert!(y0 >= 1 && y1 <= rows - 4, "{cols}x{rows}: the head's rows {y0}..{y1} leave the canvas 1..={}", rows - 4);
            assert!(x1 < cols, "{cols}x{rows}: the head's columns {x0}..{x1}");
            assert!(b[..cols].iter().all(|c| c & 0x0f == 0), "{cols}x{rows}: nothing is drawn on the status bar's row");
            assert!(b[(rows - 3) * cols..].iter().all(|c| c & 0x0f == 0), "{cols}x{rows}: nothing on the subtitle row or below it");
        }
    }
}

#[test]
fn the_head_is_centered_in_the_canvas_across_and_down() { for (cols, rows) in SCREENS { centered(&Screen::new(cols, rows).unwrap()); } }

#[test]
fn a_screen_with_no_room_for_a_head_is_refused() { assert!(Screen::new(67, 10).is_err()); assert!(Screen::new(8, 73).is_err()); }

#[test]
fn a_turn_of_the_phone_gives_the_new_grid_a_centered_head_and_keeps_the_mood_and_the_phase() {
    let mood = parse_mood(r#"{"word":"curious","weights":{"curious":1.0},"paused":true,"at":7}"#).unwrap();
    let mut s = Screen::new(67, 73).unwrap(); s.set_mood(Some(mood));
    let before = s.render(3.3); assert!(before.paused);
    for (cols, rows) in [(146, 33), (67, 73), (146, 33)] {
        s.resize(cols, rows).unwrap(); assert_eq!((s.cols(), s.rows()), (cols, rows)); centered(&s);
        let r = s.render(3.3); assert!(r.paused, "{cols}x{rows}: the pause was kept"); assert_eq!(r.bytes.len(), cols * rows);
        assert_eq!(s.pose_at(3.3).look, s.pose_at(3.3).look);
    }
    let p0 = s.pose_at(3.3); s.resize(67, 73).unwrap(); let p1 = s.pose_at(3.3);
    assert_eq!((p0.eyes, p0.look, p0.lookv, p0.curve, p0.mopen), (p1.eyes, p1.look, p1.lookv, p1.curve, p1.mopen), "the same moment of the same mood: the same pose on any grid");
    assert!(s.resize(8, 4).is_err()); assert_eq!((s.cols(), s.rows()), (67, 73), "a size too small to draw keeps the old grid");
    assert!(s.render(3.3).paused, "and the mood");
}
