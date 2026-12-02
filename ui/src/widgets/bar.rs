use gpui::{IntoElement, ParentElement, Styled, div, px, relative};

use crate::theme::{self, Token, c};

/// Size of a group against the largest one, with its selected part on top.
pub fn size_bar(total: f32, part: f32) -> impl IntoElement {
    div()
        .w_full()
        .h(px(6.))
        .relative()
        .bg(c(theme::TRACK))
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(total.clamp(0., 1.)))
                .bg(c(theme::INFO)),
        )
        .child(
            div()
                .absolute()
                .top_0()
                .left_0()
                .h_full()
                .w(relative(part.clamp(0., 1.)))
                .bg(c(theme::ALIVE)),
        )
}

/// A progress track `height` px tall filled to `value` in color `hex`.
pub fn progress(value: f32, height: f32, hex: Token) -> impl IntoElement {
    div()
        .w_full()
        .h(px(height))
        .bg(c(theme::TRACK))
        .child(div().h_full().w(relative(value.clamp(0., 1.))).bg(c(hex)))
}

/// Placeholder block for a row still being measured.
pub fn skeleton(width: f32, height: f32) -> impl IntoElement {
    div().w(px(width)).h(px(height)).bg(c(theme::TRACK))
}
