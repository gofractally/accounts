//! Public account pictures and generated token faces. Recipe 1 from psibase 6afecc2e62.
//! The input is the spelling shown to all users, including a hashed name's
//! literal # form. Neither case nor whitespace is normalized. The digest
//! never uses an account alias, device information, a clock or an RNG.
//! Keep the selection order, paths and colours fixed for this recipe.

mod angles;
mod parts;
mod token;

use crate::api::{CoinBack, Ring};
use angles::{Direction, BEADS, NOTCH, TICKS};
use std::fmt::{self, Display, Write};

const LARGE_FROM: u32 = 40;
const MAX_BATCH: usize = 64;
const MAX_LABEL: usize = 128;
const MAX_RIM: usize = 16; // Tokens' one-line inscription limit, in UTF-8 bytes.

/// Render a bounded batch with one answer per name. The SVG size is only
/// an attribute. No pixel buffer is allocated. A zero size requests 24 px.
/// Larger batches are rejected as a whole. Oversize or invalid XML labels
/// yield empty entries, preserving the positions of every other result.
pub fn pictures(accounts: Vec<String>, size: u32) -> Vec<String> {
    batch(accounts, size, |name, size| draw(name, None, size))
}

/// The caller draws its own circular image over the centre. The Accounts
/// plugin never receives an image URL or the image bytes.
pub fn rings(accounts: Vec<String>, size: u32) -> Vec<Ring> {
    batch(accounts, size, |name, size| {
        issuer_side(name, "", true, size)
    })
}

/// The issuer and its mark are common to all its tokens. The optional
/// inscription is specific to each token and never changes the opening.
pub fn backs(tokens: Vec<CoinBack>, size: u32) -> Vec<Ring> {
    batch(tokens, size, |key, size| {
        issuer_side(key.issuer, &key.rim, key.marked, size)
    })
}

fn issuer_side(name: String, words: &str, marked: bool, size: u32) -> Ring {
    if name.is_empty()
        || invalid(&name)
        || words.len() > MAX_RIM
        || invalid(words)
        || words.contains(['\u{2028}', '\u{2029}'])
    {
        return Ring::default();
    }
    let mut svg = String::with_capacity(if marked { 1024 } else { 4096 });
    let rim = paint_rim(&mut svg, &name, None, size);
    if !words.is_empty() {
        rim.inscribe(&mut svg, words);
    }
    let inside = if marked {
        rim.disc(&mut svg, &tone(rim.metal, 12));
        // The stroke straddles the circle. Its full width comes off the
        // diameter. One viewBox unit equals one percent of the image.
        num(2.0 * rim.inner - rim.stroke_width()).0 as u32
    } else {
        let face = token::Face::struck(&face_digest(name, Some("")), rim.metal);
        rim.disc(&mut svg, &face.field);
        face.paint(&mut svg, rim.inner, rim.row);
        0
    };
    svg.push_str("</svg>");
    Ring { svg, inside }
}

/// Draw the default faces of tokens that have no chosen picture. The token
/// name is the issuer's own part of the label, or # and the token number.
pub fn coins(tokens: Vec<(String, String)>, size: u32) -> Vec<String> {
    batch(tokens, size, |(issuer, token), size| {
        draw(issuer, Some(token), size)
    })
}

fn batch<T, R>(values: Vec<T>, size: u32, render: impl Fn(T, u32) -> R) -> Vec<R> {
    if values.len() > MAX_BATCH {
        return Vec::new();
    }
    let size = if size == 0 { 24 } else { size };
    values
        .into_iter()
        .map(|value| render(value, size))
        .collect()
}

fn invalid(text: &str) -> bool {
    text.len() > MAX_LABEL
        || text
            .chars()
            .any(|c| c.is_control() || matches!(c, '\u{fffe}' | '\u{ffff}'))
}

// Each choice uses a separate big-endian word of its digest.
fn pick<T: Copy>(digest: &[u8; 32], word: usize, list: &[T]) -> T {
    let i = word * 4;
    let n = u32::from_be_bytes([digest[i], digest[i + 1], digest[i + 2], digest[i + 3]]);
    list[n as usize % list.len()]
}

type Colour = (u16, u8, i16);
const OUTLINE: Colour = (2, 52, 14);

struct Hsl(Colour);
fn tone((h, s, l): Colour, change: i16) -> Hsl {
    Hsl((
        h,
        s,
        if change == 0 {
            l
        } else {
            (l + change).clamp(8, 94)
        },
    ))
}
impl Display for Hsl {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (h, s, l) = self.0;
        write!(f, "hsl({h},{s}%,{l}%)")
    }
}

// Decimal coordinates have at most two places. The scale has five.
// Keep binary64 computation but don't pull a float formatter into Wasm.
struct Decimal(i32, u32);
fn num(x: f64) -> Decimal {
    Decimal((x * 100.0 + 0.5).floor() as i32, 2)
}
impl Display for Decimal {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        if self.0 < 0 {
            f.write_char('-')?;
        }
        let value = self.0.unsigned_abs();
        let units = 10u32.pow(self.1);
        write!(f, "{}", value / units)?;
        let mut fraction = value % units;
        if fraction != 0 {
            let mut width = self.1 as usize;
            while fraction % 10 == 0 {
                fraction /= 10;
                width -= 1;
            }
            write!(f, ".{fraction:0width$}")?;
        }
        Ok(())
    }
}

struct Point(f64, Direction);
impl Display for Point {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (x, y) = self.1;
        write!(f, "{} {}", num(50.0 + self.0 * x), num(50.0 + self.0 * y))
    }
}

// The four outer outlines have fixed coordinates. The shape and its
// inscribed radius are selected together, independently of rim width.
#[derive(Clone, Copy)]
enum Blank {
    Round,
    Square,
    Eight,
    Lobed,
}
impl Blank {
    fn fits(self) -> f64 {
        match self {
            Self::Round | Self::Square => 49.75,
            Self::Eight => 47.5,
            Self::Lobed => 46.0,
        }
    }
    fn paint(self, out: &mut String, line: f64, metal: Colour) {
        match self {
            Self::Round => write!(
                out,
                r#"<circle cx="50" cy="50" r="{}""#,
                num(49.75 - line / 2.0)
            )
            .unwrap(),
            Self::Square => {
                let x = num(0.25 + line / 2.0);
                let width = num(99.5 - line);
                write!(
                    out,
                    r#"<rect x="{x}" y="{x}" width="{width}" height="{width}" rx="30""#
                )
                .unwrap();
            }
            Self::Eight => {
                out.push_str(r#"<path d=""#);
                for i in 0..8 {
                    write!(
                        out,
                        "{}{}",
                        if i == 0 { 'M' } else { 'L' },
                        Point(51.41, TICKS[3 + i * 6])
                    )
                    .unwrap();
                }
                out.push_str("Z\"");
            }
            Self::Lobed => {
                out.push_str(r#"<path d="M50 4"#);
                for i in 0..8 {
                    write!(
                        out,
                        "Q{} {}",
                        Point(58.7, TICKS[3 + i * 6]),
                        Point(46.0, TICKS[(6 + i * 6) % 48])
                    )
                    .unwrap();
                }
                out.push_str("Z\"");
            }
        }
        write!(
            out,
            r#" fill="{}" stroke="{}" stroke-width="{}" stroke-linejoin="round"/>"#,
            Hsl(metal),
            tone(metal, -30),
            num(line)
        )
        .unwrap();
    }
}

#[derive(Clone, Copy)]
enum Edge {
    Plain,
    Rimmed,
    Double,
    Wavy,
    Dashed,
    Notched,
    Reeded,
    Beaded,
}
impl Edge {
    fn paint(self, out: &mut String, inner: f64, rim: f64, metal: Colour, row: bool) {
        let mid = (rim + inner) / 2.0;
        let band = rim - inner;
        let light = tone(metal, 22);
        let dark = tone(metal, -26);
        let ring = |out: &mut String, radius: f64, colour: &Hsl, width: f64| {
            write!(out,r#"<circle cx="50" cy="50" r="{}" fill="none" stroke="{colour}" stroke-width="{}"/>"#,num(radius),num(width)).unwrap();
        };
        if !row {
            for (from, to, ink) in [(34, 2, &light), (10, 26, &tone(metal, -12))] {
                write!(out,r#"<path d="M{}A{radius} {radius} 0 0 1 {}" fill="none" stroke="{ink}" stroke-width="{}" stroke-opacity=".5"/>"#,
                    Point(mid,TICKS[from]), Point(mid,TICKS[to]), num(band*0.8), radius=num(mid)).unwrap();
            }
        }
        // In a list, pairs of adjacent rim designs share one simpler edge.
        match self {
            Self::Plain => (),
            Self::Rimmed => {
                if !row {
                    ring(out, rim - 1.6, &light, 1.6)
                }
            }
            Self::Double | Self::Wavy if row => ring(out, mid, &dark, band * 0.34),
            Self::Double => {
                ring(out, rim - 2.0, &dark, 1.6);
                ring(out, inner + 2.5, &dark, 1.6);
            }
            Self::Wavy => {
                write!(out, r#"<path d="M{}"#, Point(rim - 1.5, TICKS[0])).unwrap();
                for i in 0..12 {
                    write!(
                        out,
                        "Q{} {}",
                        Point(inner + 1.0 - band * 0.35, TICKS[4 * i + 2]),
                        Point(rim - 1.5, TICKS[(4 * i + 4) % 48])
                    )
                    .unwrap();
                }
                write!(
                    out,
                    r#"Z" fill="none" stroke="{dark}" stroke-width="2.2" stroke-linejoin="round"/>"#
                )
                .unwrap();
            }
            Self::Notched if !row => {
                out.push_str(r#"<path d=""#);
                for i in 0..12 {
                    write!(
                        out,
                        "M{}L{}L{}Z",
                        Point(rim + 0.5, NOTCH[2 * i]),
                        Point(inner + 2.0, TICKS[4 * i]),
                        Point(rim + 0.5, NOTCH[2 * i + 1])
                    )
                    .unwrap();
                }
                write!(out, r#"" fill="{dark}"/>"#).unwrap();
            }
            Self::Dashed | Self::Notched => {
                let (count, stroke, gap) = if row {
                    (6.0, 0.56, 0.44)
                } else {
                    (16.0, 0.6, 0.4)
                };
                let step = std::f64::consts::TAU * mid / count;
                write!(out,r#"<circle cx="50" cy="50" r="{}" fill="none" stroke="{dark}" stroke-width="{}" stroke-dasharray="{} {}"/>"#,num(mid),num(band*0.5),num(step*stroke),num(step*gap)).unwrap();
            }
            Self::Reeded | Self::Beaded if row => {
                for &direction in TICKS.iter().step_by(3) {
                    write!(
                        out,
                        r#"<path d="M{}L{}" stroke="{dark}" stroke-width="3.4"/>"#,
                        Point(inner + 1.5, direction),
                        Point(rim - 1.0, direction)
                    )
                    .unwrap();
                }
            }
            Self::Reeded => {
                out.push_str(r#"<path d=""#);
                for direction in TICKS {
                    write!(
                        out,
                        "M{}L{}",
                        Point(inner + 1.5, direction),
                        Point(rim - 1.0, direction)
                    )
                    .unwrap();
                }
                write!(out, r#"" stroke="{dark}" stroke-width="1.6"/>"#).unwrap();
            }
            Self::Beaded => {
                for (x, y) in BEADS {
                    write!(out,r#"<circle cx="{}" cy="{}" r="2.8" fill="{light}" stroke="{dark}" stroke-width=".6"/>"#,num(50.0+mid*x),num(50.0+mid*y)).unwrap();
                }
            }
        }
    }
}

#[derive(Clone, Copy)]
enum Pigment {
    Outline,
    Paint(i16),
    Fixed(Colour),
}
struct Layer {
    colour: Pigment,
    detail: bool,
    path: &'static str,
}
#[derive(Clone, Copy)]
struct Part {
    layers: &'static [Layer],
    // Centres in design units, radius in tenths.
    dots: &'static [(i16, i16, i32)],
}
impl Part {
    fn paint(self, out: &mut String, paint: Colour, row: bool) {
        for (index, layer) in self.layers.iter().enumerate() {
            if row && layer.detail {
                continue;
            }
            let ink = match layer.colour {
                Pigment::Outline => Hsl(OUTLINE),
                Pigment::Paint(delta) => tone(paint, delta),
                Pigment::Fixed(colour) => Hsl(colour),
            };
            write!(
                out,
                r#"<path d="{}" fill="{ink}" fill-rule="evenodd""#,
                layer.path
            )
            .unwrap();
            if row && index == 0 {
                write!(
                    out,
                    r#" stroke="{}" stroke-width="12" stroke-linejoin="round""#,
                    Hsl(OUTLINE)
                )
                .unwrap();
            }
            out.push_str("/>");
        }
        if !row {
            for &(x, y, r) in self.dots {
                write!(
                    out,
                    r#"<circle cx="{x}" cy="{y}" r="{}" fill="{}"/>"#,
                    Decimal(r, 1),
                    Hsl(OUTLINE)
                )
                .unwrap();
            }
        }
    }
}

fn label(out: &mut String, name: &str) {
    for c in name.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(c),
        }
    }
}

struct Rim {
    inner: f64,
    band: f64,
    metal: Colour,
    row: bool,
}

impl Rim {
    fn stroke_width(&self) -> f64 {
        if self.row {
            2.5
        } else {
            1.2
        }
    }

    fn inscribe(&self, out: &mut String, words: &str) {
        // Keep the opening and outside silhouette intact. Clear only the
        // occupied arc of the decorated band. Use the metal's hue at fixed
        // lightnesses so even the darkest and palest metals stay legible.
        let (h, s, _) = self.metal;
        let dark = Hsl((h, s, 12));
        let light = Hsl((h, s, 94));
        let mid = self.inner + self.band / 2.0;
        let size = if self.band < 10.0 {
            8.0
        } else if words.len() > 12 {
            9.0
        } else {
            11.5
        };
        // A half circle comfortably fits the longest line. Shorter labels
        // leave more of the edge in view. Each tick spans 7.5 degrees.
        let baseline = mid - 0.3 * size;
        let width = (0.65 * words.len() as f64 + 0.8) * size;
        let half =
            ((12.0 * width / (std::f64::consts::PI * baseline)).ceil() as usize).clamp(3, 12);
        let left = Point(mid, TICKS[48 - half]);
        let right = Point(mid, TICKS[half]);
        let radius = num(mid);
        let band = num(self.band);
        write!(out, r#"<path d="M{left}A{radius} {radius} 0 0 1 {right}" fill="none" stroke="{dark}" stroke-width="{band}" stroke-linecap="round"/>"#).unwrap();
        let left = Point(baseline, TICKS[36]);
        let right = Point(baseline, TICKS[12]);
        let radius = num(baseline);
        let font = num(size);
        write!(out, r##"<defs><path id="rim" d="M{left}A{radius} {radius} 0 0 1 {right}"/></defs><text fill="{light}" font-family="monospace" font-size="{font}" font-weight="bold" text-anchor="middle"><textPath href="#rim" startOffset="50%" xml:space="preserve">"##).unwrap();
        label(out, words);
        out.push_str("</textPath></text>");
    }

    fn disc(&self, out: &mut String, field: &Hsl) {
        let width = num(self.stroke_width());
        let stroke = tone(self.metal, -30);
        let radius = num(self.inner);
        write!(out,r#"<circle cx="50" cy="50" r="{radius}" fill="{field}" stroke="{stroke}" stroke-width="{width}"/>"#).unwrap();
    }
}

fn paint_rim(out: &mut String, name: &str, token: Option<&str>, size: u32) -> Rim {
    use Blank::*;
    use Edge::*;
    let ring = psibase::sha256(name.as_bytes());
    let row = size < LARGE_FROM;
    let metal = pick(&ring, 0, parts::METAL);
    let band = pick(&ring, 1, &[9.0, 15.0]);
    let blank = pick(&ring, 2, &[Round, Square, Eight, Lobed]);
    let edge = pick(
        &ring,
        3,
        &[Plain, Rimmed, Double, Wavy, Dashed, Notched, Reeded, Beaded],
    );
    let line = if row { 3.0 } else { 1.5 };
    let rim = blank.fits() - line - 0.25;
    let inner = rim - band;
    write!(out,r#"<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" viewBox="0 0 100 100" role="img" aria-label=""#).unwrap();
    label(out, name);
    if let Some(token) = token {
        out.push('.');
        label(out, token);
    }
    out.push_str("\">");
    blank.paint(out, line, metal);
    edge.paint(out, inner, rim, metal, row);
    Rim {
        inner,
        band,
        metal,
        row,
    }
}

// 0xff cannot occur in UTF-8. A token is hashed with one such
// separator; a robot has two. The issuer alone selects the rim.
fn face_digest(name: String, token: Option<&str>) -> [u8; 32] {
    let mut bytes = name.into_bytes();
    bytes.push(0xff);
    match token {
        Some(token) => bytes.extend_from_slice(token.as_bytes()),
        None => bytes.push(0xff),
    }
    psibase::sha256(&bytes).0
}

fn draw(name: String, token: Option<String>, size: u32) -> String {
    if invalid(&name) || token.as_deref().is_some_and(invalid) {
        return String::new();
    }
    let row = size < LARGE_FROM;
    let mut out = String::with_capacity(if token.is_some() {
        4096
    } else if row {
        8192
    } else {
        12288
    });
    let rim = paint_rim(&mut out, &name, token.as_deref(), size);
    let inner = rim.inner;
    let digest = face_digest(name, token.as_deref());
    let face = token.map(|_| token::Face::new(&digest));
    let field = match &face {
        Some(f) => &f.field,
        None => &Hsl(pick(&digest, 0, parts::FIELD)),
    };
    rim.disc(&mut out, field);
    if let Some(f) = face {
        f.paint(&mut out, inner, row);
        out.push_str("</svg>");
        return out;
    }
    let robot = digest;
    let paint = pick(&robot, 1, parts::PAINT);
    let mirrored = pick(&robot, 7, &["", "-"]);
    let scale = Decimal(((inner / 264.0) * 100000.0 + 0.5).floor() as i32, 5);
    write!(
        out,
        r#"<g transform="translate(50 50) scale({mirrored}{scale} {scale})">"#
    )
    .unwrap();
    for (word, choices) in [
        (2, parts::BODY),
        (3, parts::FACE),
        (6, parts::ACCESSORY),
        (4, parts::EYES),
        (5, parts::MOUTH),
    ] {
        pick(&robot, word, choices).paint(&mut out, paint, row);
    }
    let width = num(rim.stroke_width());
    let stroke = tone(rim.metal, -30);
    let radius = num(inner);
    write!(out,r#"</g><circle cx="50" cy="50" r="{radius}" fill="none" stroke="{stroke}" stroke-width="{width}"/></svg>"#).unwrap();
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn recipe_one_svg_bytes() {
        // Fixed public vectors from the original renderer. Never compute
        // expectations from another implementation during a build.
        for (name, size, expected) in [
            (
                "alice7",
                24,
                "3bcbc98778dc59f6db2c7ecd73033126690f2b8b105f229f358e116abd966ecb",
            ),
            (
                "alice7",
                64,
                "75a33a1a029cbe0277391990f495a4b7b803a95aba52bddd82963585a6b91ff1",
            ),
            (
                "mybank",
                24,
                "c4f288205995bf38a61b1804dc32727991284a0e59cf3e1fa0b31cc2f4f4095e",
            ),
            (
                "psi",
                64,
                "f4eb8f94a368ac05442e10c3d59e8b3a32e9b97e94e34bdb8b1511520683c5c3",
            ),
            (
                "#nl7nt5uncutia",
                39,
                "73133845d6b7128ac395ae0b0c07fac974b0fdfcf4c6edc218d2159a5aa3a165",
            ),
            (
                "#nl7nt5uncutia",
                40,
                "dae42d744e04788c9753f955a4395b3358c9f44fb9a7262ed518f615a150a951",
            ),
            (
                "zürich",
                24,
                "cb1151eb53103bb15b37270aa0edbc66f3d1a7adfc5e8a862fea8d5c895fd9a5",
            ),
            (
                "alice+1",
                u32::MAX,
                "3da1779b2420e072e0aed6fb81d9d96606339ccc8e9c14d4f5055cbf806a7bd4",
            ),
        ] {
            let svg = pictures(vec![name.to_owned()], size);
            let digest = psibase::sha256(svg[0].as_bytes());
            let text: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(text, expected, "{name} at {size} px");
        }
    }

    #[test]
    fn recipe_one_picture_frames() {
        // Recipe 1 from 6afecc2e62, picture on the issuer side with the
        // image omitted. Its original image width gives the inside value.
        for (name, size, inside, expected) in [
            (
                "alice",
                0,
                5600,
                "903e5870d22d0e261de4f935c8e0adf2b80cba3d324192fa687116ee13e5a754",
            ),
            (
                "alice",
                48,
                6030,
                "a91c9e9ab9e71ce91e056d5c86f9baeef6d924dfaf271fecfa8041dc504b2009",
            ),
            (
                "#nl7nt5uncutia",
                39,
                6050,
                "11d598de6218e2d8ee4752eba969a8ecd8d91fffbb13a64d3292e563b1f641f8",
            ),
            (
                "#nl7nt5uncutia",
                40,
                6480,
                "b86d8f3de48697ce7247ad4cdd24eb6b86b019ff16fe0373fb47343b8c56bd66",
            ),
            (
                "alice+1",
                u32::MAX,
                7230,
                "aa5fe48d182a57ae3d9b10d9e74d7f5775a4ce4a6b65588db083aa899b4b6324",
            ),
        ] {
            let frames = rings(vec![name.to_owned()], size);
            let frame = &frames[0];
            assert_eq!(frame.inside, inside);
            let digest = psibase::sha256(frame.svg.as_bytes());
            let text: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(text, expected, "{name} at {size} px");
        }
    }

    #[test]
    fn frames_keep_invalid_slots_and_escape_labels() {
        let names = vec![
            "alice".into(),
            String::new(),
            "x".repeat(MAX_LABEL + 1),
            "bad\0".into(),
            "<&>".into(),
            "alice".into(),
        ];
        let frames = rings(names.clone(), 0);
        assert_eq!(frames, rings(names, 24));
        assert_eq!(&frames[1..4], vec![Ring::default(); 3]);
        assert!(frames[4].svg.contains(r#"aria-label="&lt;&amp;&gt;""#));
        assert_eq!(frames[0], frames[5]);
        assert_eq!(rings(vec!["alice".into(); MAX_BATCH], 24).len(), MAX_BATCH);
        assert!(rings(vec!["alice".into(); MAX_BATCH + 1], 24).is_empty());
    }

    #[test]
    fn bounded_batch_preserves_order_and_escaped_labels() {
        let input = vec![
            "alice".into(),
            "<&'\"/>".into(),
            "alice".into(),
            "x".repeat(MAX_LABEL + 1),
            "bad\0".into(),
        ];
        let images = pictures(input.clone(), 0);
        assert_eq!(images, pictures(input, 24));
        assert_eq!(images.len(), 5);
        assert_eq!(images[0], images[2]);
        assert!(images[1].contains(r#"aria-label="&lt;&amp;&#39;&quot;/&gt;""#));
        assert!(images[3].is_empty() && images[4].is_empty());
        assert!(pictures(vec!["alice".into(); MAX_BATCH + 1], 24).is_empty());
        assert_eq!(
            pictures(vec!["alice".into(); MAX_BATCH], 24).len(),
            MAX_BATCH
        );
    }
}

#[cfg(test)]
mod token_tests {
    use super::*;

    #[test]
    fn generated_coin_recipe_one_svg_bytes() {
        for (issuer, token, size, expected) in [
            (
                "mybank",
                "usd",
                24,
                "fbabbf109c406e3588fad3b32e6c533de8dfc3f96a8298097671ac04c69ce072",
            ),
            (
                "mybank",
                "usd",
                64,
                "d59d7d2c0912551fdf74d1e89de767e6e73f22ff71a1df01e8cf93c39871dee2",
            ),
            (
                "#nl7nt5uncutia",
                "bitcoin",
                39,
                "2f56956765c0e9bb0f44ed39f0962d6db5e6faddd40b8ab6ebcc85b87a70416b",
            ),
            (
                "#nl7nt5uncutia",
                "bitcoin",
                40,
                "455a3e86680e65f08ae9e197b613eda57586175e06dae42aafbb6cbd1c3577d0",
            ),
            (
                "alice",
                "bitcoin",
                u32::MAX,
                "4c36a3562da29b4561cfcc530ef4756fc254f5ccc2040e80fbd01838859945c3",
            ),
        ] {
            let svg = coins(vec![(issuer.into(), token.into())], size);
            let digest = psibase::sha256(svg[0].as_bytes());
            let text: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(text, expected, "{issuer}.{token} at {size} px");
        }
    }

    fn back(issuer: &str, rim: &str, marked: bool) -> CoinBack {
        CoinBack {
            issuer: issuer.into(),
            rim: rim.into(),
            marked,
        }
    }

    #[test]
    fn generated_issuer_side_recipe_one_svg_bytes() {
        // Recipe 1 issuer side from 6afecc2e62. The figure depends only on
        // the issuer, has the metal's colours and omits the front's marks.
        for (issuer, size, expected) in [
            (
                "alice",
                0,
                "573222fb54a2415f6ab757646acd902225b72bab0c312f1d86eea47670474832",
            ),
            (
                "#nl7nt5uncutia",
                39,
                "1cadf6bb4db36c3d7bb41e879dc1cacd7091330ca2344c6c19c18dbd70e4c007",
            ),
            (
                "#nl7nt5uncutia",
                40,
                "bb6818469d0078e9f546c0048bdf6d44c33cba487a9b6b80db9dfae7558de83a",
            ),
        ] {
            let sides = backs(vec![back(issuer, "", false)], size);
            assert_eq!(sides[0].inside, 0);
            let digest = psibase::sha256(sides[0].svg.as_bytes());
            let text: String = digest.iter().map(|b| format!("{b:02x}")).collect();
            assert_eq!(text, expected, "{issuer} at {size} px");
        }
    }

    #[test]
    fn inscriptions_keep_the_opening_and_escape_text() {
        let sides = backs(
            vec![
                back("psi", "", true),
                back("psi", "A & <B>", true),
                back("psi", "A & <B>", false),
            ],
            40,
        );
        assert_eq!(sides[0], rings(vec!["psi".into()], 40)[0]);
        assert!(sides[0].inside > 0);
        assert_eq!(sides[0].inside, sides[1].inside);
        assert_eq!(sides[2].inside, 0);
        for side in &sides[1..] {
            assert!(side.svg.contains("A &amp; &lt;B&gt;</textPath>"));
            assert!(!side.svg.contains("<image"));
        }
        assert_ne!(sides[1].svg, sides[2].svg);
    }

    #[test]
    fn issuer_sides_check_utf8_lengths_and_preserve_bad_slots() {
        let sides = backs(
            vec![
                back("alice", "éééééééé", true),
                back("alice", "ééééééééx", true),
                back("", "hello", true),
                back("alice", "line\u{2028}break", false),
                back("alice", "éééééééé", true),
            ],
            0,
        );
        assert!(!sides[0].svg.is_empty());
        assert!(sides[1..4].iter().all(|side| *side == Ring::default()));
        assert_eq!(sides[0], sides[4]);
        let keys = |n| (0..n).map(|_| back("alice", "", false)).collect();
        assert_eq!(backs(keys(MAX_BATCH), 0).len(), MAX_BATCH);
        assert!(backs(keys(MAX_BATCH + 1), 0).is_empty());
    }

    #[test]
    fn token_labels_and_batch_positions() {
        let key = ("alice".to_owned(), "bitcoin".to_owned());
        let inputs = vec![
            key.clone(),
            ("alice".into(), "<&>".into()),
            ("alice".into(), "x".repeat(MAX_LABEL + 1)),
            key,
        ];
        let fronts = coins(inputs.clone(), 24);
        assert_eq!(fronts[0], fronts[3]);
        assert!(fronts[0].contains(r#"aria-label="alice.bitcoin""#));
        assert!(fronts[1].contains(r#"aria-label="alice.&lt;&amp;&gt;""#));
        assert!(fronts[2].is_empty());
        assert_eq!(coins(inputs, 0), fronts);
    }
}
