//! The app's own path (bundled assets, `Face::render_pose`) equals the Python reference renderer cell for cell at the grids a phone draws (tests/golden/phone.json, made by tools/gen_golden.py).
//! A frame is two layers of rows: `g` (the head's cells; an accent cell is a space) and `a` (the accent cells; every other cell is a space).
use babydroid_face::Face;
use graphlink_face::Pose;
use serde_json::Value;
use std::fs;

fn golden() -> Value { serde_json::from_str(&fs::read_to_string(format!("{}/tests/golden/phone.json", env!("CARGO_MANIFEST_DIR"))).unwrap()).unwrap() }
fn pose(v: &Value) -> Pose { let a: Vec<f64> = v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect(); Pose { eyes: a[0], look: a[1], lookv: a[2], browr: a[3], brows: a[4], curve: a[5], mopen: a[6], cross: 0.0 } }

#[test]
fn the_app_draws_what_the_reference_draws_at_the_phones_grids() {
    let g = golden(); let ramp: Vec<char> = g["ramp"].as_str().unwrap().chars().collect();
    let (mut bad, mut all, mut frames) = (0usize, 0usize, 0usize);
    for (key, want) in g["frames"].as_object().unwrap() {
        let (size, pn) = key.split_once(':').unwrap(); let (w, h) = size.split_once('x').unwrap();
        let (w, h): (usize, usize) = (w.parse().unwrap(), h.parse().unwrap());
        let face = Face::new(w, h).unwrap(); let bytes = face.render_pose(&pose(&g["poses"][pn]));
        assert_eq!(bytes.len(), w * h, "{key}: one byte a cell");
        let (gr, ar): (Vec<&str>, Vec<&str>) = (want["g"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect(), want["a"].as_array().unwrap().iter().map(|r| r.as_str().unwrap()).collect());
        for j in 0..h { let (gc, ac): (Vec<char>, Vec<char>) = (gr[j].chars().collect(), ar[j].chars().collect());
            for i in 0..w {
                let b = bytes[j * w + i]; let (glyph, accent) = ((b & 0x0f) as usize, b & 0x10 != 0);
                let (wg, wa) = if ac[i] != ' ' { (ramp.iter().position(|c| *c == ac[i]).unwrap(), true) } else { (ramp.iter().position(|c| *c == gc[i]).unwrap(), false) };
                all += 1; if (glyph, accent) != (wg, wa) { bad += 1; }
            } }
        frames += 1;
    }
    eprintln!("{frames} frames, {} of {all} cells equal", all - bad);
    assert!(frames >= 30 && bad == 0, "{bad} of {all} cells differ in {frames} frames");
}

#[test]
fn a_grid_that_is_too_small_to_draw_is_refused_not_a_crash() {
    assert!(Face::new(0, 0).is_err());
    assert!(Face::new(8, 4).is_err(), "too few cells for a head: refused with a reason");
}
