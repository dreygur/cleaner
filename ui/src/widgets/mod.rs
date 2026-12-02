//! Building blocks shared by every screen. Each is square cornered and
//! takes its colors from `theme`.

mod bar;
mod button;
mod check;
mod glyph;
mod segmented;
mod tag;

use std::rc::Rc;

use gpui::{
    App, Div, FontWeight, IntoElement, ParentElement, SharedString, Styled, Window, div, px,
};

use crate::theme::{self, MONO, TEXT_3, c};

pub use bar::{progress, size_bar, skeleton};
pub use button::{Button, Kind};
pub use check::{Checkbox, Switch};
#[cfg(feature = "shot")]
pub use glyph::freeze;
pub use glyph::{Glyph, Status, chevron, status};
pub use segmented::{Segment, segmented};
pub use tag::{TagKind, pill, tag};

/// What a widget does when used; it gets the window and app, not the event,
/// so a click and a key press run the same code.
pub type Act = Rc<dyn Fn(&mut Window, &mut App)>;

/// Section label: small caps, muted.
pub fn overline(text: impl Into<SharedString>) -> Div {
    div()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(TEXT_3))
        .child(text.into())
}

/// Data text: sizes, paths, rule ids, commands.
pub fn mono(text: impl Into<SharedString>) -> Div {
    div()
        .font_family(MONO)
        .text_size(px(12.5))
        .child(text.into())
}

/// A command shown as code on a raised chip.
pub fn code(text: impl Into<SharedString>) -> Div {
    mono(text)
        .px(px(6.))
        .bg(c(theme::RAISED))
        .border_1()
        .border_color(c(theme::LINE))
}

/// Text and code runs that wrap word by word, as a sentence would.
pub fn segs(parts: &[crate::view::Seg]) -> impl IntoElement + use<> {
    let pieces: Vec<Div> = parts
        .iter()
        .flat_map(|s| {
            if s.code {
                vec![code(s.text.clone())]
            } else {
                s.text
                    .split_inclusive(' ')
                    .map(|w| div().child(w.to_string()))
                    .collect()
            }
        })
        .collect();
    div()
        .flex()
        .flex_wrap()
        .items_center()
        .gap_y(px(4.))
        .children(pieces)
}
