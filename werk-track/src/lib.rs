//! Track model, generator and renderer for the Werkudoro line tracer sims.
//!
//! A `Track` is a list of bezier-free primitives (line segments and circular
//! arcs) plus a stroke width. We keep it deliberately simple so it can be
//! rasterised into either:
//!
//!   - a 2D occupancy grid for Wokwi's floor texture, or
//!   - a list of wall patches for Webots.
//!
//! See [`../docs/track-format.md`](../../docs/track-format.md) for the YAML
//! authoring format. This crate loads plain JSON for now; YAML support lands
//! when we add a `serde_yaml` dep.

#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};

/// One stroke primitive. Coordinates are in millimetres, origin bottom-left.
/// A primitive contributes a black line of `width_mm` between two points or
/// along a circular arc.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Primitive {
    /// Straight line from `a` to `b`.
    Line {
        ax: f32,
        ay: f32,
        bx: f32,
        by: f32,
        width_mm: f32,
    },
    /// Circular arc centred at `(cx, cy)` with radius `r`, sweeping
    /// `start_rad` -> `start_rad + sweep_rad` (positive = CCW in math coords,
    /// which is CW on screen because Y is flipped — pick one and be careful).
    Arc {
        cx: f32,
        cy: f32,
        r: f32,
        start_rad: f32,
        sweep_rad: f32,
        width_mm: f32,
    },
}

/// A complete track: primitives + bookkeeping.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Track {
    pub name: String,
    pub width_mm: f32,  // default width applied when a primitive omits it
    pub length_mm: f32, // physical extent: floor larger than this
    pub primitives: Vec<Primitive>,
}

impl Track {
    /// The classic beginner loop: a rounded rectangle.
    pub fn demo_loop() -> Self {
        let (w, h) = (1500.0_f32, 1000.0);
        let r = 250.0;
        let cx_l = r; // leftmost arc centre x
        let cx_r = w - r; // rightmost arc centre x
        let cy = h / 2.0;
        let line = 18.0; // 18 mm wide black line, typical for line tracers
                         // Top and bottom straight sections + two semicircular caps.
        let primitives = vec![
            Primitive::Line {
                ax: cx_l,
                ay: cy + r,
                bx: cx_r,
                by: cy + r,
                width_mm: line,
            },
            Primitive::Line {
                ax: cx_l,
                ay: cy - r,
                bx: cx_r,
                by: cy - r,
                width_mm: line,
            },
            Primitive::Arc {
                cx: cx_r,
                cy,
                r,
                start_rad: -std::f32::consts::FRAC_PI_2,
                sweep_rad: std::f32::consts::PI,
                width_mm: line,
            },
            Primitive::Arc {
                cx: cx_l,
                cy,
                r,
                start_rad: std::f32::consts::FRAC_PI_2,
                sweep_rad: std::f32::consts::PI,
                width_mm: line,
            },
        ];
        Self {
            name: "demo-loop".into(),
            width_mm: line,
            length_mm: w.max(h),
            primitives,
        }
    }

    /// Busiest: rasterise to a monochrome occupancy grid (true = black line).
    pub fn rasterize(&self, grid_w: usize, grid_h: usize) -> Vec<bool> {
        // Walk every pixel and check whether it's within `width_mm/2` of any
        // primitive. O(grid * primitives) — fine for a 256x256 demo grid.
        let mut grid = vec![false; grid_w * grid_h];
        let scale_x = grid_w as f32 / self.length_mm;
        let scale_y = grid_h as f32 / self.length_mm;
        for j in 0..grid_h {
            for i in 0..grid_w {
                let px = i as f32 / scale_x;
                let py = j as f32 / scale_y;
                grid[j * grid_w + i] = self
                    .primitives
                    .iter()
                    .any(|p| distance_to(px, py, p) < (p.width() / 2.0));
            }
        }
        grid
    }

    /// Render an SVG string. Pixel size = `*scale` mm per pixel.
    pub fn to_svg(&self, scale: f32) -> String {
        // Y flipped so the SVG displays like a top-down view (origin top-left).
        let w = (self.length_mm * scale) as u32;
        let h = w;
        let mut s = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' width='{w}' height='{h}' viewBox='0 0 {w} {h}'>\n<rect width='100%' height='100%' fill='white'/>\n<g fill='black' stroke='black'>\n",
            w = w, h = h
        );
        for p in &self.primitives {
            let wpx = (p.width() * scale).max(1.0);
            match *p {
                Primitive::Line { ax, ay, bx, by, .. } => s.push_str(&format!(
                    "<line x1='{}' y1='{}' x2='{}' y2='{}' stroke='black' stroke-width='{}' stroke-linecap='round'/>\n",
                    ax * scale, (self.length_mm - ay) * scale,
                    bx * scale, (self.length_mm - by) * scale, wpx
                )),
                Primitive::Arc { cx, cy, r, start_rad, sweep_rad, .. } => {
                    let (sx, sy) = (cx + r * start_rad.cos(), cy + r * start_rad.sin());
                    let end = start_rad + sweep_rad;
                    let (ex, ey) = (cx + r * end.cos(), cy + r * end.sin());
                    let large = if sweep_rad.abs() > std::f32::consts::PI { 1 } else { 0 };
                    let sweep = if sweep_rad > 0.0 { 0 } else { 1 }; // svg sweep + y-flip
                    s.push_str(&format!(
                        "<path d='M {} {} A {} {} 0 {} {} {} {}' stroke='black' stroke-width='{}' fill='none'/>\n",
                        sx * scale, (self.length_mm - sy) * scale,
                        r * scale, r * scale, large, sweep,
                        ex * scale, (self.length_mm - ey) * scale, wpx
                    ));
                }
            }
        }
        s.push_str("</g>\n</svg>\n");
        s
    }
}

impl Primitive {
    fn width(&self) -> f32 {
        match *self {
            Primitive::Line { width_mm, .. } | Primitive::Arc { width_mm, .. } => width_mm,
        }
    }
}

/// Perpendicular distance from point `(px, py)` to a primitive.
fn distance_to(px: f32, py: f32, p: &Primitive) -> f32 {
    match *p {
        Primitive::Line { ax, ay, bx, by, .. } => {
            let dx = bx - ax;
            let dy = by - ay;
            let len2 = dx * dx + dy * dy;
            if len2 < 1e-9 {
                return ((px - ax).powi(2) + (py - ay).powi(2)).sqrt();
            }
            let t = ((px - ax) * dx + (py - ay) * dy) / len2;
            let cx = ax + t.clamp(0.0, 1.0) * dx;
            let cy = ay + t.clamp(0.0, 1.0) * dy;
            ((px - cx).powi(2) + (py - cy).powi(2)).sqrt()
        }
        Primitive::Arc { cx, cy, r, .. } => ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - r,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn demo_loop_rasterizes_some_pixels() {
        let t = Track::demo_loop();
        let grid = t.rasterize(64, 64);
        // Some pixels should be on, some off — sanity against empty/all-on.
        let on = grid.iter().filter(|b| **b).count();
        let off = grid.len() - on;
        assert!(
            on > 0 && off > 0,
            "rasterizer produced degenerate grid: on={on} off={off}"
        );
    }

    #[test]
    fn svg_contains_line_tag() {
        let t = Track::demo_loop();
        let s = t.to_svg(0.1);
        assert!(s.contains("<line"), "missing <line> in svg: {s}");
        assert!(s.contains("</svg>"));
    }

    #[test]
    fn json_roundtrip_preserves_track() {
        let t = Track::demo_loop();
        let s = serde_json::to_string(&t).unwrap();
        let back: Track = serde_json::from_str(&s).unwrap();
        assert_eq!(t, back);
    }

    #[test]
    fn distance_to_line_endpoints() {
        let p = Primitive::Line {
            ax: 0.0,
            ay: 0.0,
            bx: 10.0,
            by: 0.0,
            width_mm: 2.0,
        };
        assert!((distance_to(5.0, 0.0, &p) - 0.0).abs() < 1e-6);
        assert!((distance_to(5.0, 3.0, &p) - 3.0).abs() < 1e-6);
        // past the endpoint: distance goes to the endpoint, not the projection
        assert!((distance_to(15.0, 0.0, &p) - 5.0).abs() < 1e-6);
    }
}
