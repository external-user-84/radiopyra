//! The spectrum bars drawn into one image per frame.
//!
//! Drawn as 48 separate Slint rectangles, every frame made the renderer
//! track and repaint each bar (~1 % of a core at 20 fps). One image of
//! 200 × 56 logical pixels, drawn here at the window's physical resolution,
//! costs the renderer a single copy. The look is the same: dark gradient
//! glass, white bars with falling peaks and a soft reflection on top.

use slint::{Image, Rgb8Pixel, SharedPixelBuffer};

/// Logical size of the display inside its 1 px border.
pub const WIDTH: f32 = 198.0;
pub const HEIGHT: f32 = 54.0;

/// Background gradient: (position 0..1, grey level).
const BG: [(f32, f32); 3] = [(0.0, 0x6a as f32), (0.55, 0x24 as f32), (1.0, 0x11 as f32)];

fn background(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    for w in BG.windows(2) {
        let ((t0, v0), (t1, v1)) = (w[0], w[1]);
        if t <= t1 {
            return v0 + (v1 - v0) * (t - t0) / (t1 - t0);
        }
    }
    BG[BG.len() - 1].1
}

/// Draw the bars (`levels`, `peaks` in 0..1) at `scale` physical pixels per
/// logical pixel.
pub fn render(levels: &[f32], peaks: &[f32], scale: f32) -> Image {
    let scale = scale.max(0.5);
    let w = (WIDTH * scale).round() as u32;
    let h = (HEIGHT * scale).round() as u32;
    // opaque RGB: the renderer copies it without blending
    let mut buf = SharedPixelBuffer::<Rgb8Pixel>::new(w.max(1), h.max(1));
    // Coordinates as in the old Slint layout, relative to the inner area
    // (the border took 1 px): bars at x = 3 + 8 i, 6 wide; bottom at 3.
    let px = |v: f32| (v * scale).round() as i32;
    let inner_h = HEIGHT + 2.0 - 8.0; // the old (root.height - 8px)
    let mut columns = vec![(i32::MAX, i32::MAX); w as usize]; // (bar top, peak top)
    for (i, v) in levels.iter().enumerate() {
        let x0 = px(3.0 + i as f32 * 8.0);
        let x1 = px(3.0 + i as f32 * 8.0 + 6.0);
        let bar_h = (inner_h * v.clamp(0.0, 1.0)).max(1.0);
        let top = px(HEIGHT - 3.0 - bar_h);
        let peak = peaks.get(i).copied().unwrap_or(0.0);
        let peak_top = if peak > 0.02 {
            px(HEIGHT - 5.0 - inner_h * peak.clamp(0.0, 1.0))
        } else {
            i32::MAX
        };
        for x in x0.max(0)..x1.min(w as i32) {
            columns[x as usize] = (top, peak_top);
        }
    }
    let bar_bottom = px(HEIGHT - 3.0);
    let peak_h = px(2.0).max(1);
    let glass_h = (HEIGHT + 2.0) * 0.45 * scale;
    let pixels = buf.make_mut_slice();
    for y in 0..h as i32 {
        // the gradient spans the whole display, border included
        let t = ((y as f32 + 0.5) / scale + 1.0) / (HEIGHT + 2.0);
        let bg = background(t);
        // reflection: white from alpha 0x28 at the top to 0x05 at its end
        let gy = y as f32 + 0.5;
        let glass = if gy < glass_h {
            (0x28 as f32 + (0x05 - 0x28) as f32 * gy / glass_h) / 255.0
        } else {
            0.0
        };
        let row = &mut pixels[(y as u32 * w) as usize..((y as u32 + 1) * w) as usize];
        for (x, p) in row.iter_mut().enumerate() {
            let (top, peak_top) = columns[x];
            let base = if (y >= top && y < bar_bottom) || (y >= peak_top && y < peak_top + peak_h) {
                0xec as f32
            } else {
                bg
            };
            let v = (base + (255.0 - base) * glass).round() as u8;
            *p = Rgb8Pixel { r: v, g: v, b: v };
        }
    }
    Image::from_rgb8(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn draws_bars_at_physical_size() {
        let img = render(&[1.0, 0.0], &[0.5, 0.0], 1.5);
        let size = img.size();
        assert_eq!((size.width, size.height), (297, 81));
        let px = img.to_rgb8().unwrap();
        let at = |x: u32, y: u32| px.as_slice()[(y * size.width + x) as usize].r;
        // a full bar near the bottom of the first column, background next to it
        assert!(at(8, 70) > 0xd0);
        assert!(at(8 + 12 * 2, 70) < 0x40);
    }
}
