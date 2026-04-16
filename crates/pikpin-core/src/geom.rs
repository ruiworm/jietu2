//! Geometry primitives in physical pixel space.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

impl Point {
    pub const ZERO: Self = Self { x: 0, y: 0 };
    pub fn new(x: i32, y: i32) -> Self {
        Self { x, y }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Size {
    pub w: u32,
    pub h: u32,
}

impl Size {
    pub fn new(w: u32, h: u32) -> Self {
        Self { w, h }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub w: u32,
    pub h: u32,
}

impl Rect {
    pub const ZERO: Self = Self { x: 0, y: 0, w: 0, h: 0 };

    pub fn new(x: i32, y: i32, w: u32, h: u32) -> Self {
        Self { x, y, w, h }
    }

    /// Build a rect from two corner points (any two opposite corners).
    pub fn from_corners(a: Point, b: Point) -> Self {
        let x = a.x.min(b.x);
        let y = a.y.min(b.y);
        let w = (a.x - b.x).unsigned_abs();
        let h = (a.y - b.y).unsigned_abs();
        Self { x, y, w, h }
    }

    pub fn left(&self) -> i32 { self.x }
    pub fn top(&self) -> i32 { self.y }
    pub fn right(&self) -> i32 { self.x + self.w as i32 }
    pub fn bottom(&self) -> i32 { self.y + self.h as i32 }
    pub fn size(&self) -> Size { Size::new(self.w, self.h) }
    pub fn is_empty(&self) -> bool { self.w == 0 || self.h == 0 }

    pub fn contains(&self, p: Point) -> bool {
        p.x >= self.left() && p.x < self.right() && p.y >= self.top() && p.y < self.bottom()
    }

    /// Clamp `self` to the bounds of `outer`.
    pub fn clamped_to(&self, outer: Rect) -> Rect {
        let l = self.left().max(outer.left());
        let t = self.top().max(outer.top());
        let r = self.right().min(outer.right());
        let b = self.bottom().min(outer.bottom());
        if r <= l || b <= t {
            Rect::ZERO
        } else {
            Rect::new(l, t, (r - l) as u32, (b - t) as u32)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn from_corners_handles_reversed_order() {
        let r = Rect::from_corners(Point::new(10, 20), Point::new(5, 8));
        assert_eq!(r, Rect::new(5, 8, 5, 12));
    }

    #[test]
    fn contains_is_half_open() {
        let r = Rect::new(0, 0, 10, 10);
        assert!(r.contains(Point::new(0, 0)));
        assert!(!r.contains(Point::new(10, 10)));
    }

    #[test]
    fn clamp_to_outer() {
        let inner = Rect::new(-5, -5, 20, 20);
        let outer = Rect::new(0, 0, 10, 10);
        assert_eq!(inner.clamped_to(outer), Rect::new(0, 0, 10, 10));
    }
}
