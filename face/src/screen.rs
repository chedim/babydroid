//! The whole screen's grid: row 0 the status bar, rows 1 to rows - 4 the canvas, row rows - 3 the subtitle (the console's layout, docs/console-face.md). The face is the largest square box the canvas allows, placed so that the head
//! (the cells of the neutral pose that are not blank) is centered in the canvas, across and down, and lies wholly inside it. A resize keeps the mood: the animator is a function of the mood and the clock, so the same moment of the same mood is drawn on the new grid.
use crate::{Face, Mood, Rendered};
use graphlink_face::Pose;

const TOP_ROWS: usize = 1;       // the status bar
const BOTTOM_ROWS: usize = 3;    // the subtitle row and two spare: the canvas ends before them

pub struct Screen { cols: usize, rows: usize, face: Face, x0: i64, y0: i64, mood: Option<Mood> }

fn neutral() -> Pose { Pose { eyes: 0.55, look: 0.0, lookv: 0.0, browr: 0.0, brows: 0.0, curve: 0.1, mopen: 0.0, cross: 0.0 } }

impl Screen {
    pub fn new(cols: usize, rows: usize) -> Result<Screen, String> { let (face, x0, y0) = Screen::place(cols, rows)?; Ok(Screen { cols, rows, face, x0, y0, mood: None }) }

    fn place(cols: usize, rows: usize) -> Result<(Face, i64, i64), String> {
        if rows < TOP_ROWS + BOTTOM_ROWS { return Err(format!("{rows} rows: no room for a canvas")); }
        let canvas = rows - TOP_ROWS - BOTTOM_ROWS;
        let (fr, fc) = { let r = canvas.min(cols / 2); (r, 2 * r) };
        let face = Face::new(fc, fr)?;
        // the head's box inside the face's grid: the cells of the neutral pose that are not blank
        let b = face.render_pose(&neutral());
        let (mut i0, mut j0, mut i1, mut j1) = (usize::MAX, usize::MAX, 0usize, 0usize);
        for (k, c) in b.iter().enumerate() { if c & 0x0f != 0 { let (i, j) = (k % fc, k / fc); i0 = i0.min(i); i1 = i1.max(i); j0 = j0.min(j); j1 = j1.max(j); } }
        if i0 == usize::MAX { (i0, j0, i1, j1) = (0, 0, fc - 1, fr - 1); }
        // the offset that puts the box's middle on the canvas's middle, kept so that the whole box is inside it
        let place = |first: usize, last: usize, lo: i64, hi: i64| -> i64 { let want = ((lo + hi) as f64 / 2.0 - (first + last) as f64 / 2.0).round() as i64; want.min(hi - last as i64).max(lo - first as i64) };
        Ok((face, place(i0, i1, 0, cols as i64 - 1), place(j0, j1, TOP_ROWS as i64, (rows - BOTTOM_ROWS) as i64 - 1)))
    }

    /// the grid of a new size; the mood stays. A size too small to draw a head is refused and the old grid stays.
    pub fn resize(&mut self, cols: usize, rows: usize) -> Result<(), String> { let (face, x0, y0) = Screen::place(cols, rows)?; *self = Screen { cols, rows, face, x0, y0, mood: self.mood.take() }; Ok(()) }
    pub fn set_mood(&mut self, mood: Option<Mood>) { self.mood = mood; }
    pub fn cols(&self) -> usize { self.cols }
    pub fn rows(&self) -> usize { self.rows }
    pub fn pose_at(&self, t_s: f64) -> Pose { self.face.pose_at(self.mood.as_ref(), t_s) }

    /// the whole screen's grid with the face placed in it; every other cell is blank
    pub fn render_pose(&self, pose: &Pose) -> Vec<u8> {
        let f = self.face.render_pose(pose); let (fc, fr) = (self.face.cols() as i64, self.face.rows() as i64);
        let mut out = vec![0u8; self.cols * self.rows];
        for j in 0..fr { let y = self.y0 + j; if y < TOP_ROWS as i64 || y >= (self.rows - BOTTOM_ROWS) as i64 { continue; }
            for i in 0..fc { let x = self.x0 + i; if x >= 0 && x < self.cols as i64 { out[y as usize * self.cols + x as usize] = f[(j * fc + i) as usize]; } } }
        out
    }
    pub fn render(&self, t_s: f64) -> Rendered { Rendered { bytes: self.render_pose(&self.pose_at(t_s)), paused: self.mood.as_ref().map_or(false, |m| m.paused) } }
}
