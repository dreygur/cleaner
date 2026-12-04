use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use gpui::{IntoElement, ParentElement, PathBuilder, Styled, canvas, div, point, px};

use crate::theme::{self, Token, c, ca};

/// Glyphs are drawn in a 24 unit box, like the design's SVGs.
const UNITS: f32 = 24.;
/// One turn of the working spinner.
const TURN_SECS: f32 = 1.2;
const STROKE: f32 = 2.;

const TICK: &[&[(f32, f32)]] = &[&[(5., 12.5), (9.5, 17.), (19., 7.5)]];
const CROSS: &[&[(f32, f32)]] = &[&[(6., 6.), (18., 18.)], &[(18., 6.), (6., 18.)]];
const DOWN: &[&[(f32, f32)]] = &[&[(6., 9.), (12., 15.), (18., 9.)]];
const UP: &[&[(f32, f32)]] = &[&[(6., 15.), (12., 9.), (18., 15.)]];
/// A square frame with one corner open, spun while working.
const FRAME: &[&[(f32, f32)]] = &[&[(4., 9.), (4., 4.), (20., 4.), (20., 20.), (4., 20.)]];
/// Two tracks with square knobs, the Settings mark.
const SLIDERS: &[&[(f32, f32)]] = &[
    &[(4., 8.), (7., 8.)],
    &[(7., 6.), (11., 6.), (11., 10.), (7., 10.), (7., 6.)],
    &[(11., 8.), (20., 8.)],
    &[(4., 16.), (13., 16.)],
    &[(13., 14.), (17., 14.), (17., 18.), (13., 18.), (13., 14.)],
    &[(17., 16.), (20., 16.)],
];

/// Window controls drawn when the compositor leaves decorations to the app.
const MINIMIZE: &[&[(f32, f32)]] = &[&[(6., 12.), (18., 12.)]];
const MAXIMIZE: &[&[(f32, f32)]] = &[&[(6., 6.), (18., 6.), (18., 18.), (6., 18.), (6., 6.)]];

/// Set by the screenshot mode so spinners hold one frame.
static FROZEN: AtomicBool = AtomicBool::new(false);

#[cfg(feature = "shot")]
pub fn freeze() {
    FROZEN.store(true, Ordering::Relaxed);
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    Tick,
    Cross,
    Down,
    Up,
    Spinner,
    Sliders,
    Minimize,
    Maximize,
}

fn lines(g: Glyph) -> &'static [&'static [(f32, f32)]] {
    match g {
        Glyph::Tick => TICK,
        Glyph::Cross => CROSS,
        Glyph::Down => DOWN,
        Glyph::Up => UP,
        Glyph::Spinner => FRAME,
        Glyph::Sliders => SLIDERS,
        Glyph::Minimize => MINIMIZE,
        Glyph::Maximize => MAXIMIZE,
    }
}

/// Spinner angle in radians, from a clock shared by every spinner.
fn angle() -> f32 {
    static START: OnceLock<Instant> = OnceLock::new();
    if FROZEN.load(Ordering::Relaxed) {
        return 0.;
    }
    let t = START.get_or_init(Instant::now).elapsed().as_secs_f32();
    (t / TURN_SECS).fract() * std::f32::consts::TAU
}

/// A stroked glyph `size` px square in color `hex`.
pub fn glyph(g: Glyph, size: f32, hex: Token) -> impl IntoElement {
    let spin = g == Glyph::Spinner;
    let turn = if spin { angle() } else { 0. };
    let color = c(hex);
    div().size(px(size)).flex_none().child(
        canvas(
            |_, _, _| (),
            move |bounds, _, window, _| {
                let scale = size / UNITS;
                let (sin, cos) = turn.sin_cos();
                let at = |(x, y): (f32, f32)| {
                    let (dx, dy) = (x - UNITS / 2., y - UNITS / 2.);
                    let (rx, ry) = (
                        dx * cos - dy * sin + UNITS / 2.,
                        dx * sin + dy * cos + UNITS / 2.,
                    );
                    point(
                        bounds.origin.x + px(rx * scale),
                        bounds.origin.y + px(ry * scale),
                    )
                };
                for line in lines(g) {
                    let mut b = PathBuilder::stroke(px(STROKE * scale.max(0.75)));
                    b.move_to(at(line[0]));
                    for p in &line[1..] {
                        b.line_to(at(*p));
                    }
                    if let Ok(path) = b.build() {
                        window.paint_path(path, color);
                    }
                }
                if spin && !FROZEN.load(Ordering::Relaxed) {
                    window.request_animation_frame();
                }
            },
        )
        .size_full(),
    )
}

pub fn chevron(open: bool) -> impl IntoElement {
    glyph(
        if open { Glyph::Up } else { Glyph::Down },
        16.,
        theme::TEXT_3,
    )
}

/// Status as a glyph, so it never rests on color alone.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Done,
    Working,
    Failed,
    Waiting,
}

pub fn status(s: Status) -> impl IntoElement {
    let cell = div()
        .size(px(16.))
        .flex_none()
        .flex()
        .items_center()
        .justify_center();
    match s {
        Status::Done => cell
            .bg(ca(theme::ALIVE, 0.18))
            .child(div().size(px(8.)).bg(c(theme::ALIVE))),
        Status::Working => cell.child(glyph(Glyph::Spinner, 16., theme::WARN)),
        Status::Failed => cell.child(glyph(Glyph::Cross, 14., theme::DANGER)),
        Status::Waiting => cell.child(div().size(px(8.)).border_1().border_color(c(theme::TEXT_3))),
    }
}
