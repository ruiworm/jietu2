//! Rasterize annotations onto an `RgbaImage` so we can save or copy a
//! final, flattened result.
//!
//! The UI overlays annotations live via egui `Painter`. For export we need
//! to bake them into the RGBA bitmap — that's what this module does.
//!
//! v0.1 supports rect / arrow / pen / mosaic. Text and Number are drawn
//! as simple filled shapes in the MVP (the UI can render crisp versions
//! via egui, but the exported file won't include them until v0.2).

use crate::model::{Annotation, Color as ModelColor};
use image::{Rgba, RgbaImage};
use imageproc::drawing;

fn rgba(c: ModelColor) -> Rgba<u8> {
    Rgba([c.r, c.g, c.b, c.a])
}

/// Draw every `annotations` on top of `img` in-place.
pub fn render_onto(img: &mut RgbaImage, annotations: &[Annotation]) {
    for a in annotations {
        draw_annotation(img, a);
    }
}

fn draw_annotation(img: &mut RgbaImage, a: &Annotation) {
    match a {
        Annotation::Rect { x, y, w, h, style, filled } => {
            let color = rgba(style.color);
            if *filled {
                let rect = imageproc::rect::Rect::at(*x as i32, *y as i32)
                    .of_size((*w as u32).max(1), (*h as u32).max(1));
                drawing::draw_filled_rect_mut(img, rect, color);
            } else {
                let width = style.width.max(1.0) as i32;
                for d in 0..width {
                    let rect = imageproc::rect::Rect::at(*x as i32 + d, *y as i32 + d)
                        .of_size(
                            (*w as i32 - 2 * d).max(1) as u32,
                            (*h as i32 - 2 * d).max(1) as u32,
                        );
                    drawing::draw_hollow_rect_mut(img, rect, color);
                }
            }
        }
        Annotation::Arrow { from, to, style } => {
            let color = rgba(style.color);
            draw_thick_line(img, *from, *to, style.width, color);
            draw_arrow_head(img, *from, *to, style.width, color);
        }
        Annotation::Pen(stroke) => {
            let color = rgba(stroke.style.color);
            for w in stroke.points.windows(2) {
                draw_thick_line(img, w[0], w[1], stroke.style.width, color);
            }
        }
        Annotation::Text { x, y, text, size, color } => {
            // MVP: draw as a filled translucent pill as a placeholder so exports
            // at least show something where the text is. Proper glyph baking is
            // a v0.2 task (ab_glyph / fontdue integration).
            let c = rgba(*color);
            let w = (text.chars().count() as f32 * size * 0.6) as i32;
            let rect = imageproc::rect::Rect::at(*x as i32, *y as i32)
                .of_size(w.max(1) as u32, (*size as u32).max(1));
            drawing::draw_filled_rect_mut(img, rect, Rgba([c[0], c[1], c[2], 80]));
        }
        Annotation::Number { cx, cy, index: _, color } => {
            let c = rgba(*color);
            let r = 14_i32;
            drawing::draw_filled_circle_mut(img, (*cx as i32, *cy as i32), r, c);
        }
        Annotation::Mosaic { x, y, w, h, block } => {
            mosaic_region(img, *x as i32, *y as i32, *w as u32, *h as u32, (*block).max(2));
        }
    }
}

fn draw_thick_line(
    img: &mut RgbaImage,
    from: (f32, f32),
    to: (f32, f32),
    width: f32,
    color: Rgba<u8>,
) {
    let w = width.max(1.0) as i32;
    let half = w / 2;
    for dx in -half..=half {
        for dy in -half..=half {
            drawing::draw_line_segment_mut(
                img,
                (from.0 + dx as f32, from.1 + dy as f32),
                (to.0 + dx as f32, to.1 + dy as f32),
                color,
            );
        }
    }
}

fn draw_arrow_head(
    img: &mut RgbaImage,
    from: (f32, f32),
    to: (f32, f32),
    width: f32,
    color: Rgba<u8>,
) {
    let (dx, dy) = (to.0 - from.0, to.1 - from.1);
    let len = (dx * dx + dy * dy).sqrt().max(1e-3);
    let ux = dx / len;
    let uy = dy / len;
    let head = (width * 5.0).max(12.0);
    let wing = head * 0.6;
    // rotate ±30°
    let (cos_a, sin_a) = (0.866, 0.5);
    let left = (
        to.0 - head * (ux * cos_a - uy * sin_a),
        to.1 - head * (uy * cos_a + ux * sin_a),
    );
    let right = (
        to.0 - head * (ux * cos_a + uy * sin_a),
        to.1 - head * (uy * cos_a - ux * sin_a),
    );
    draw_thick_line(img, to, left, wing.max(2.0), color);
    draw_thick_line(img, to, right, wing.max(2.0), color);
}

/// Simple block-average mosaic.
fn mosaic_region(img: &mut RgbaImage, x: i32, y: i32, w: u32, h: u32, block: u32) {
    let (iw, ih) = (img.width() as i32, img.height() as i32);
    let x0 = x.max(0);
    let y0 = y.max(0);
    let x1 = (x + w as i32).min(iw);
    let y1 = (y + h as i32).min(ih);
    if x1 <= x0 || y1 <= y0 { return; }

    let block = block as i32;
    let mut by = y0;
    while by < y1 {
        let mut bx = x0;
        while bx < x1 {
            let bx_end = (bx + block).min(x1);
            let by_end = (by + block).min(y1);
            let (mut r, mut g, mut b, mut a) = (0u32, 0u32, 0u32, 0u32);
            let mut n = 0u32;
            for yy in by..by_end {
                for xx in bx..bx_end {
                    let p = img.get_pixel(xx as u32, yy as u32).0;
                    r += p[0] as u32;
                    g += p[1] as u32;
                    b += p[2] as u32;
                    a += p[3] as u32;
                    n += 1;
                }
            }
            if n > 0 {
                let c = Rgba([(r / n) as u8, (g / n) as u8, (b / n) as u8, (a / n) as u8]);
                for yy in by..by_end {
                    for xx in bx..bx_end {
                        img.put_pixel(xx as u32, yy as u32, c);
                    }
                }
            }
            bx += block;
        }
        by += block;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Color, StrokeStyle};

    #[test]
    fn renders_rect_without_panicking() {
        let mut img = RgbaImage::from_pixel(64, 64, Rgba([255, 255, 255, 255]));
        let a = Annotation::Rect {
            x: 10.0, y: 10.0, w: 20.0, h: 20.0,
            style: StrokeStyle { color: Color::RED, width: 2.0 },
            filled: false,
        };
        render_onto(&mut img, &[a]);
        // pixel at (10,10) should be red-ish
        let p = img.get_pixel(10, 10).0;
        assert!(p[0] > 200 && p[1] < 100);
    }

    #[test]
    fn mosaic_changes_region() {
        let mut img = RgbaImage::from_fn(32, 32, |x, _| {
            if x < 16 { Rgba([0, 0, 0, 255]) } else { Rgba([255, 255, 255, 255]) }
        });
        let a = Annotation::Mosaic { x: 0.0, y: 0.0, w: 32.0, h: 32.0, block: 16 };
        render_onto(&mut img, &[a]);
        // each 16x16 block should now be uniform
        let p00 = img.get_pixel(0, 0).0;
        let p01 = img.get_pixel(15, 15).0;
        assert_eq!(p00, p01);
    }
}
