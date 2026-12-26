//! babydroid-face: the face of the Android app. `graphlink-face` draws the character (the same cells as the console) and `animator` turns Memo's mood file into its pose; `jni` is the door the app calls.
pub mod animator;
pub mod jni;
mod screen;
pub use screen::Screen;
pub use animator::{parse_mood, Blend, Mood, Poses};

use graphlink_face::{FaceR, Params, Pose};

/// the smallest grid a head is drawn on (proposal: below it the head is a blob)
const MIN_COLS: usize = 16;
const MIN_ROWS: usize = 12;

/// the baby (the one character the kernel draws so far) on a grid of `cols` by `rows` cells; the characters are data (assets/characters.json, the graphlink copy is canonical)
pub struct Face { cols: usize, rows: usize, kernel: FaceR, poses: Poses }
/// one frame: a byte a cell, the glyph (0..15, the ramp ` .'`:-~=+*oxX#%@`) in the low four bits and 0x10 for the accent layer; `paused` is the seat's pause, for the view to dim
pub struct Rendered { pub bytes: Vec<u8>, pub paused: bool }

impl Face {
    pub fn new(cols: usize, rows: usize) -> Result<Face, String> {
        if cols < MIN_COLS || rows < MIN_ROWS { return Err(format!("a {cols} by {rows} grid is too small to draw a head (at least {MIN_COLS} by {MIN_ROWS})")); }
        let params = Params::load(include_str!("../assets/base.json"), include_str!("../assets/characters.json"), "baby")?;
        Ok(Face { cols, rows, kernel: FaceR::new(&params, cols, rows), poses: Poses::bundled() })
    }
    pub fn render_pose(&self, pose: &Pose) -> Vec<u8> {
        let f = self.kernel.render(pose, 0.0);
        (0..self.rows).flat_map(|j| (0..self.cols).map(move |i| (j, i))).map(|(j, i)| { let c = f.cell(j, i); c.glyph | if c.accent { 0x10 } else { 0 } }).collect()
    }
    pub fn cols(&self) -> usize { self.cols }
    pub fn rows(&self) -> usize { self.rows }
    pub fn pose_at(&self, mood: Option<&Mood>, t_s: f64) -> Pose { self.poses.pose_at(mood, t_s) }
    pub fn render(&self, mood: Option<&Mood>, t_s: f64) -> Rendered { Rendered { bytes: self.render_pose(&self.pose_at(mood, t_s)), paused: mood.map_or(false, |m| m.paused) } }
}
