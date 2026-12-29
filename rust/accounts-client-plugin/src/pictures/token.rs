//! Token faces, coin recipe 1. The issuer supplies the ring and the
//! issuer plus the token's own spelling select the figure and colours.

use super::{
    angles::{Fold, FOLDS, MARKS},
    num, pick, Colour, Direction, Hsl, Point,
};
use std::fmt::Write;

const FIELDS: &[(Colour, bool)] = &[
    ((206, 90, 84), false),
    ((58, 90, 84), false),
    ((126, 52, 79), false),
    ((300, 72, 96), false),
    ((314, 90, 87), false),
    ((28, 90, 81), false),
    ((14, 90, 12), true),
    ((196, 86, 22), true),
    ((30, 90, 22), true),
    ((120, 80, 13), true),
    ((300, 46, 23), true),
    ((222, 90, 16), true),
];

// Each ink has a light-field and a dark-field version.
const INKS: &[(Colour, Colour)] = &[
    ((346, 86, 38), (14, 88, 75)),
    ((50, 90, 22), (60, 88, 56)),
    ((158, 50, 14), (120, 90, 50)),
    ((204, 82, 32), (174, 90, 67)),
    ((244, 90, 29), (212, 90, 75)),
    ((258, 90, 50), (88, 44, 59)),
    ((294, 88, 36), (298, 90, 78)),
    ((312, 90, 20), (290, 90, 93)),
];

#[derive(Clone, Copy)]
enum Figure {
    Petals,
    Star,
    Rose,
    Nested,
    Rays,
    Dots,
    Wheel,
    Blades,
}
#[derive(Clone, Copy)]
enum Centre {
    None,
    Eye,
    Dot,
}

pub(super) struct Face {
    pub field: Hsl,
    ink: Hsl,
    figure: Figure,
    fold: Fold,
    centre: Centre,
    marks: usize,
    pose: usize,
}

fn rotate((x, y): Direction, (c, s): Direction) -> Direction {
    (x * c - y * s, y * c + x * s)
}
fn reverse((c, s): Direction) -> Direction {
    (c, -s)
}

fn circle(out: &mut String, point: Point, r: f64, fill: &Hsl) {
    let Point(distance, (x, y)) = point;
    write!(
        out,
        r#"<circle cx="{}" cy="{}" r="{}" fill="{fill}"/>"#,
        num(50.0 + x * distance),
        num(50.0 + y * distance),
        num(r)
    )
    .unwrap();
}

impl Face {
    pub fn new(digest: &[u8; 32]) -> Self {
        use Figure::*;
        let (field, dark) = pick(digest, 0, FIELDS);
        let (on_light, on_dark) = pick(digest, 1, INKS);
        Self {
            field: Hsl(field),
            ink: Hsl(if dark { on_dark } else { on_light }),
            figure: pick(
                digest,
                2,
                &[Petals, Star, Rose, Nested, Rays, Dots, Wheel, Blades],
            ),
            fold: pick(digest, 3, FOLDS),
            centre: pick(digest, 4, &[Centre::None, Centre::Eye, Centre::Dot]),
            marks: pick(digest, 5, &[1, 2, 3, 4, 5]),
            pose: pick(digest, 6, &[0, 1]),
        }
    }
    /// Recipe 1 uses the empty token name for the issuer's figure, struck
    /// in the ring's metal. Only a front carries marks below the figure.
    pub fn struck(digest: &[u8; 32], metal: Colour) -> Self {
        Self {
            field: super::tone(metal, 12),
            ink: super::tone(metal, -40),
            marks: 0,
            ..Self::new(digest)
        }
    }

    pub fn paint(&self, out: &mut String, inner: f64, row: bool) {
        let reach = inner - if row { 5.0 } else { 6.0 };
        let field = &self.field;
        let ink = &self.ink;
        self.draw_figure(out, reach, row);
        match self.centre {
            Centre::None => (),
            Centre::Eye => {
                let r = num(reach * if row { 0.3 } else { 0.2 });
                let width = if row { "3.5" } else { "2.4" };
                write!(out,r#"<circle cx="50" cy="50" r="{r}" fill="{field}" stroke="{ink}" stroke-width="{width}"/>"#).unwrap();
            }
            Centre::Dot => {
                circle(
                    out,
                    Point(0., (0., 0.)),
                    reach * if row { 0.34 } else { 0.3 },
                    ink,
                );
                if !row {
                    circle(out, Point(0., (0., 0.)), reach * 0.13, field);
                }
            }
        }
        if !row {
            // Centre the marks below the figure, fourteen degrees apart.
            for i in 0..self.marks {
                circle(
                    out,
                    Point(inner - 3.2, MARKS[5 - self.marks + 2 * i]),
                    1.9,
                    ink,
                );
            }
        }
    }

    fn draw_figure(&self, out: &mut String, r: f64, row: bool) {
        use Figure::*;
        let ink = &self.ink;
        let n = self.fold.times;
        let axis = |i: usize| self.fold.axis[self.pose + i];
        let vertex = |i: usize| if i == 0 { 'M' } else { 'L' };
        let path = r#"<path d=""#;
        match self.figure {
            Petals => {
                out.push_str(path);
                for i in 0..n {
                    let p = axis(i * 2);
                    let left = Point(r * 0.75, rotate(p, reverse(self.fold.petal)));
                    let right = Point(r * 0.75, rotate(p, self.fold.petal));
                    write!(out, "M50 50Q{left} {}Q{right} 50 50Z", Point(r, p)).unwrap();
                }
                write!(out, r#"" fill="{ink}"/>"#).unwrap();
            }
            Star => {
                out.push_str(path);
                let inner = r * if row { 0.5 } else { 0.42 };
                for i in 0..n * 2 {
                    write!(
                        out,
                        "{}{}",
                        vertex(i),
                        Point(if i % 2 == 0 { r } else { inner }, axis(i))
                    )
                    .unwrap();
                }
                write!(out, r#"Z" fill="{ink}"/>"#).unwrap();
            }
            Rose => {
                let corner = |i: usize| Point(r * if i % 2 == 0 { 1.12 } else { 0.3 }, axis(i));
                // Curves pass through side midpoints, with the unrounded corners
                // as control points. Round only after finding the midpoint.
                let middle = |i: usize| {
                    let Point(a, (x, y)) = corner(i);
                    let Point(b, (u, v)) = corner(i + 1);
                    let x = num(((50.0 + a * x) + (50.0 + b * u)) / 2.0);
                    let y = num(((50.0 + a * y) + (50.0 + b * v)) / 2.0);
                    format!("{x} {y}")
                };
                let width = if row { 4 } else { 3 };
                write!(out, "{path}M{}", middle(n * 2 - 1)).unwrap();
                for i in 0..n * 2 {
                    write!(out, "Q{} {}", corner(i), middle(i)).unwrap();
                }
                write!(out,r#"Z" fill="{ink}" fill-opacity=".35" stroke="{ink}" stroke-width="{width}" stroke-linejoin="round"/>"#).unwrap();
            }
            Nested => {
                for level in 0..3 {
                    let distance = r * (1.0 - level as f64 * 0.3);
                    out.push_str(path);
                    for i in 0..n {
                        write!(out, "{}{}", vertex(i), Point(distance, axis(i * 2 + level)))
                            .unwrap();
                    }
                    let colour = if level == 1 { &self.field } else { ink };
                    write!(out, r#"Z" fill="{colour}"/>"#).unwrap();
                }
            }
            Rays => {
                out.push_str(path);
                for i in 0..n {
                    let p = axis(i * 2);
                    let left = Point(r * 0.3, rotate(p, reverse(self.fold.petal)));
                    let right = Point(r * 0.3, rotate(p, self.fold.petal));
                    let a = Point(r, rotate(p, reverse(self.fold.ray)));
                    let b = Point(r, rotate(p, self.fold.ray));
                    write!(out, "M{left}L{a}L{b}L{right}Z").unwrap();
                }
                write!(out, r#"" fill="{ink}"/>"#).unwrap();
            }
            Dots => {
                let dot = (r * 0.26).min(2.0 * r / n as f64);
                for i in 0..n {
                    circle(out, Point(r * 0.72, axis(i * 2)), dot, ink);
                }
            }
            Wheel => {
                let distance = r * 0.86;
                let width = num(r * if row { 0.2 } else { 0.16 });
                write!(out,r#"<circle cx="50" cy="50" r="{}" fill="none" stroke="{ink}" stroke-width="{width}"/>"#,num(distance)).unwrap();
                out.push_str(path);
                for i in 0..n {
                    write!(out, "M50 50L{}", Point(distance, axis(i * 2))).unwrap();
                }
                let width = num(r * if row { 0.17 } else { 0.13 });
                write!(out, r#"" stroke="{ink}" stroke-width="{width}"/>"#).unwrap();
            }
            Blades => {
                out.push_str(path);
                for i in 0..n {
                    let p = axis(i * 2);
                    let top = Point(r, p);
                    let tip = Point(r * 0.95, axis(i * 2 + 1));
                    let end = Point(r * 0.42, rotate(p, self.fold.blade));
                    write!(out, "M50 50L{top}Q{tip} {end}Z").unwrap();
                }
                write!(out, r#"" fill="{ink}"/>"#).unwrap();
            }
        }
    }
}
