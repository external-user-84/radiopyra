//! The animated pyra of the "about" window.
//!
//! The software renderer cannot rotate or scale elements, so each frame is
//! put together here as an SVG: the parts of the program icon
//! (`ui/radiopyra.svg`) under a changing transform, with the face drawn to
//! suit. At this size a frame costs about a millisecond, and only while the
//! window is open.

use std::fmt::Write;
use std::sync::OnceLock;

use slint::Image;

static ICON: &str = include_str!("../ui/radiopyra.svg");

/// How long the hop and the laugh after a click last.
pub const LAUGH: f32 = 1.5;

/// The picture's size in the icon's units: the icon (1254 × 1254) with
/// room above for the hop and at the sides for the sway.
const VIEW: (f32, f32, f32, f32) = (-20.0, -130.0, 1294.0, 1394.0);

const DARK: &str = "#531802";
const SKIN: &str = "#f4b349";

/// The filled shapes of the icon in drawing order.
fn shapes() -> &'static [&'static str] {
    static SHAPES: OnceLock<Vec<&'static str>> = OnceLock::new();
    SHAPES.get_or_init(|| {
        let mut out = Vec::new();
        // the thin contour lines come first, in a group of their own
        let mut rest = ICON.split_once("</g>").map_or(ICON, |(_, r)| r);
        while let Some(start) = rest
            .find("<path")
            .into_iter()
            .chain(rest.find("<ellipse"))
            .min()
        {
            let Some(len) = rest[start..].find("/>") else {
                break;
            };
            out.push(&rest[start..start + len + 2]);
            rest = &rest[start + len + 2..];
        }
        out
    })
}

// which shape is which
const WAVES_OUTER: [usize; 2] = [0, 1];
const WAVES_INNER: [usize; 2] = [2, 3];
const BODY: [usize; 7] = [4, 5, 6, 7, 11, 12, 13];
const EYES: [usize; 2] = [8, 9];
const SMILE: usize = 10;

/// What the pyra is doing at one moment.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Pose {
    /// Degrees, around the bottom of the body.
    sway: f32,
    /// Height off the ground, in icon units.
    hop: f32,
    /// Vertical stretch (the width does the opposite).
    stretch: f32,
    waves_inner: f32,
    waves_outer: f32,
    /// 0 = the icon's closed, smiling eyes; 1 = wide open.
    eyes: f32,
    /// Where the open eyes look: -1 left … 1 right.
    look: f32,
    laugh: bool,
}

/// `t`: seconds since the window opened; `poked`: seconds since the last
/// click, if any; `bass`: loudness of the low notes, 0–1 (0 = silence).
fn pose(t: f32, poked: Option<f32>, bass: f32) -> Pose {
    use std::f32::consts::TAU;
    let wave = |period: f32, delay: f32| {
        // a pulse running outwards from the antenna
        let p = ((t - delay) / period).rem_euclid(1.0);
        0.18 + 0.82 * (1.0 - p).powi(2)
    };
    let bass = bass.clamp(0.0, 1.0);
    let mut pose = Pose {
        sway: 2.6 * (t * TAU / 3.2).sin(),
        hop: 70.0 * bass * bass,
        stretch: 1.0 + 0.012 * (t * TAU / 2.4).sin() + 0.05 * bass,
        waves_inner: wave(1.8, 0.0),
        waves_outer: wave(1.8, 0.35),
        eyes: 0.0,
        look: 0.0,
        laugh: false,
    };
    // every 8 s: eyes open for a while, a look left and right, a blink
    let c = t.rem_euclid(8.0);
    let ramp = |from: f32, to: f32| ((c - from) / (to - from)).clamp(0.0, 1.0);
    let blink = 1.0 - (1.0 - ((c - 6.2).abs() / 0.13)).max(0.0);
    pose.eyes = ramp(4.0, 4.2) * (1.0 - ramp(7.2, 7.4)) * blink;
    pose.look = 2.0 * ramp(5.4, 5.6) - ramp(4.7, 4.9) - ramp(6.1, 6.3);
    if let Some(p) = poked.filter(|p| *p < LAUGH) {
        // two and a half hops, each lower than the one before
        let left = 1.0 - p / LAUGH;
        let bounce = (p / LAUGH * std::f32::consts::PI * 3.0).sin().abs();
        pose.hop = pose.hop.max(110.0 * bounce * left);
        // squashed on the ground, stretched in the air
        pose.stretch = 1.0 + (bounce - 0.45) * 0.12 * left;
        pose.sway = 6.0 * left * (p * TAU * 2.0).sin();
        pose.eyes = 0.0;
        pose.laugh = true;
    }
    pose
}

/// The body has a hole behind each part of the face; when the part is not
/// shown, its shape in the body's colour closes the hole.
fn patch(shape: usize) -> String {
    let skin = format!(r#"fill="{SKIN}" stroke="{SKIN}" stroke-width="8""#);
    shapes()
        .get(shape)
        .map(|s| s.replacen(&format!(r#"fill="{DARK}""#), &skin, 1))
        .unwrap_or_default()
}

fn svg(pose: &Pose) -> String {
    let s = shapes();
    let mut out = String::with_capacity(ICON.len());
    let (x, y, w, h) = VIEW;
    let _ = write!(
        out,
        r#"<svg xmlns="http://www.w3.org/2000/svg" width="{w}" height="{h}" viewBox="{x} {y} {w} {h}"><g transform="translate(627 {:.1}) rotate({:.2}) scale({:.4} {:.4}) translate(-627 -1230)">"#,
        1230.0 - pose.hop,
        pose.sway,
        2.0 - pose.stretch,
        pose.stretch,
    );
    let mut group = |opacity: f32, which: &[usize]| {
        let _ = write!(out, r#"<g opacity="{opacity:.2}">"#);
        for i in which {
            out.push_str(s.get(*i).copied().unwrap_or(""));
        }
        out.push_str("</g>");
    };
    group(pose.waves_outer, &WAVES_OUTER);
    group(pose.waves_inner, &WAVES_INNER);
    group(1.0, &BODY);
    if pose.eyes < 0.12 {
        group(1.0, &EYES);
    } else {
        out.extend(EYES.map(patch));
        for cx in [487.0, 767.0] {
            let ry = 62.0 * pose.eyes;
            let _ = write!(
                out,
                r##"<ellipse cx="{cx}" cy="742" rx="50" ry="{ry:.1}" fill="{DARK}"/><ellipse cx="{:.1}" cy="{:.1}" rx="17" ry="{:.1}" fill="#fff6e0"/>"##,
                cx + 14.0 + 16.0 * pose.look,
                742.0 - ry * 0.35,
                19.0 * pose.eyes,
            );
        }
    }
    if pose.laugh {
        out.push_str(&patch(SMILE));
        let _ = write!(
            out,
            r##"<path fill="{DARK}" d="M 512 832 Q 629 880 746 832 Q 752 975 629 978 Q 506 975 512 832 Z"/><path fill="#d9694a" d="M 562 942 Q 629 896 696 942 Q 670 966 629 966 Q 588 966 562 942 Z"/>"##
        );
    } else {
        out.push_str(s.get(SMILE).copied().unwrap_or(""));
    }
    out.push_str("</g></svg>");
    out
}

/// One frame of the animation (see [`pose`] for the arguments).
pub fn frame(t: f32, poked: Option<f32>, bass: f32) -> Option<Image> {
    Image::load_from_svg_data(svg(&pose(t, poked, bass)).as_bytes()).ok()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn knows_the_icon() {
        // the shapes are picked by number: a redrawn icon needs new numbers
        assert_eq!(shapes().len(), 14);
        assert!(shapes()[EYES[0]].contains("M 422.51 775.47"));
        assert!(shapes()[SMILE].contains("M 717.03 832.75"));
    }

    #[test]
    fn blinks_laughs_and_lands() {
        assert_eq!(pose(1.0, None, 0.0).eyes, 0.0);
        assert!(pose(5.0, None, 0.0).eyes > 0.9);
        assert!(pose(6.2, None, 0.0).eyes < 0.1);
        let p = pose(5.0, Some(0.2), 0.0);
        assert!(p.laugh && p.hop > 50.0 && p.eyes == 0.0);
        let after = pose(5.0, Some(LAUGH + 0.1), 0.0);
        assert!(!after.laugh && after.hop == 0.0);
        for i in 0..16 {
            assert!(frame(i as f32 * 0.5, Some(i as f32 * 0.1), 0.7).is_some());
        }
    }
}
