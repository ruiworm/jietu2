//! In-memory annotation canvas — list of shapes plus undo/redo stacks.

use crate::model::{Annotation, PenStroke, StrokeStyle};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tool {
    None,
    Rect,
    Arrow,
    Pen,
    Text,
    Number,
    Mosaic,
    Eraser,
}

impl Default for Tool {
    fn default() -> Self { Self::None }
}

#[derive(Debug, Default)]
pub struct Canvas {
    annotations: Vec<Annotation>,
    /// Stack of operations that undo can reverse.
    /// Each entry is an index + the original value if it existed (for erase/edit).
    undo_stack: Vec<Op>,
    redo_stack: Vec<Op>,
    /// Monotonically increasing counter used by the Number tool.
    next_number: u32,
    pub tool: Tool,
    pub style: StrokeStyle,
}

#[derive(Debug, Clone)]
enum Op {
    Add(usize),
    Remove { index: usize, value: Annotation },
}

impl Canvas {
    pub fn new() -> Self {
        Self { next_number: 1, ..Default::default() }
    }

    pub fn annotations(&self) -> &[Annotation] { &self.annotations }

    pub fn push(&mut self, a: Annotation) {
        let idx = self.annotations.len();
        self.annotations.push(a);
        self.undo_stack.push(Op::Add(idx));
        self.redo_stack.clear();
    }

    /// Remove any annotation whose bounding box contains `(px, py)`.
    /// Returns true if something was erased.
    pub fn erase_at(&mut self, px: f32, py: f32) -> bool {
        if let Some(idx) = self.find_hit(px, py) {
            let value = self.annotations.remove(idx);
            self.undo_stack.push(Op::Remove { index: idx, value });
            self.redo_stack.clear();
            true
        } else {
            false
        }
    }

    pub fn undo(&mut self) {
        let Some(op) = self.undo_stack.pop() else { return };
        match &op {
            Op::Add(idx) => {
                if *idx < self.annotations.len() {
                    let removed = self.annotations.remove(*idx);
                    self.redo_stack.push(Op::Remove { index: *idx, value: removed });
                }
            }
            Op::Remove { index, value } => {
                let index = (*index).min(self.annotations.len());
                self.annotations.insert(index, value.clone());
                self.redo_stack.push(Op::Add(index));
            }
        }
    }

    pub fn redo(&mut self) {
        let Some(op) = self.redo_stack.pop() else { return };
        match &op {
            Op::Add(idx) => {
                if *idx < self.annotations.len() {
                    let removed = self.annotations.remove(*idx);
                    self.undo_stack.push(Op::Remove { index: *idx, value: removed });
                }
            }
            Op::Remove { index, value } => {
                let index = (*index).min(self.annotations.len());
                self.annotations.insert(index, value.clone());
                self.undo_stack.push(Op::Add(index));
            }
        }
    }

    pub fn clear(&mut self) {
        self.annotations.clear();
        self.undo_stack.clear();
        self.redo_stack.clear();
        self.next_number = 1;
    }

    /// Allocate the next sequence number for a Number annotation.
    pub fn take_number(&mut self) -> u32 {
        let n = self.next_number;
        self.next_number += 1;
        n
    }

    /// Quick hit-test used by the eraser tool.
    /// Top-most (last drawn) match wins.
    fn find_hit(&self, px: f32, py: f32) -> Option<usize> {
        for (i, a) in self.annotations.iter().enumerate().rev() {
            if hit_test(a, px, py) {
                return Some(i);
            }
        }
        None
    }

    /// Convenience: start and commit a pen stroke (used by UI when finger goes up).
    pub fn commit_pen_stroke(&mut self, points: Vec<(f32, f32)>, style: StrokeStyle) {
        if points.len() < 2 { return; }
        self.push(Annotation::Pen(PenStroke { points, style }));
    }
}

fn hit_test(a: &Annotation, px: f32, py: f32) -> bool {
    let pad = 6.0;
    match a {
        Annotation::Rect { x, y, w, h, .. } => {
            px >= *x - pad && px <= *x + *w + pad && py >= *y - pad && py <= *y + *h + pad
        }
        Annotation::Arrow { from, to, .. } => {
            // segment-distance check
            segment_dist_sq((px, py), *from, *to) <= pad * pad
        }
        Annotation::Pen(s) => s
            .points
            .windows(2)
            .any(|w| segment_dist_sq((px, py), w[0], w[1]) <= pad * pad),
        Annotation::Text { x, y, size, text, .. } => {
            let w = text.chars().count() as f32 * size * 0.6;
            px >= *x - pad && px <= *x + w + pad && py >= *y - pad && py <= *y + size + pad
        }
        Annotation::Number { cx, cy, .. } => {
            let r = 16.0 + pad;
            (px - cx).powi(2) + (py - cy).powi(2) <= r * r
        }
        Annotation::Mosaic { x, y, w, h, .. } => {
            px >= *x && px <= *x + *w && py >= *y && py <= *y + *h
        }
    }
}

fn segment_dist_sq(p: (f32, f32), a: (f32, f32), b: (f32, f32)) -> f32 {
    let (ax, ay) = a;
    let (bx, by) = b;
    let (px, py) = p;
    let dx = bx - ax;
    let dy = by - ay;
    let len_sq = dx * dx + dy * dy;
    if len_sq < 1e-6 {
        let ex = px - ax;
        let ey = py - ay;
        return ex * ex + ey * ey;
    }
    let t = (((px - ax) * dx + (py - ay) * dy) / len_sq).clamp(0.0, 1.0);
    let cx = ax + t * dx;
    let cy = ay + t * dy;
    let ex = px - cx;
    let ey = py - cy;
    ex * ex + ey * ey
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, StrokeStyle};

    fn rect(x: f32, y: f32) -> Annotation {
        Annotation::Rect {
            x, y, w: 10.0, h: 10.0,
            style: StrokeStyle { color: Color::RED, width: 2.0 },
            filled: false,
        }
    }

    #[test]
    fn undo_and_redo_roundtrip() {
        let mut c = Canvas::new();
        c.push(rect(0.0, 0.0));
        c.push(rect(20.0, 20.0));
        assert_eq!(c.annotations().len(), 2);
        c.undo();
        assert_eq!(c.annotations().len(), 1);
        c.redo();
        assert_eq!(c.annotations().len(), 2);
    }

    #[test]
    fn erase_and_undo_restores() {
        let mut c = Canvas::new();
        c.push(rect(0.0, 0.0));
        assert!(c.erase_at(5.0, 5.0));
        assert_eq!(c.annotations().len(), 0);
        c.undo();
        assert_eq!(c.annotations().len(), 1);
    }

    #[test]
    fn take_number_increments() {
        let mut c = Canvas::new();
        assert_eq!(c.take_number(), 1);
        assert_eq!(c.take_number(), 2);
        c.clear();
        assert_eq!(c.take_number(), 1);
    }
}
