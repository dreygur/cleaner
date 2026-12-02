use gpui::{
    FontWeight, IntoElement, ParentElement, SharedString, Styled, div, prelude::FluentBuilder, px,
};

use super::glyph::{Status, status};
use super::mono;
use crate::theme::{self, c, ca};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TagKind {
    Ok,
    Warn,
    Bad,
}

/// A 24px badge with a tinted fill and border.
pub fn tag(text: impl Into<SharedString>, kind: TagKind) -> impl IntoElement {
    let (hex, ink) = match kind {
        TagKind::Ok => (theme::ALIVE, theme::ALIVE),
        TagKind::Warn => (theme::WARN, theme::WARN),
        TagKind::Bad => (theme::DANGER, theme::DANGER_TEXT),
    };
    div()
        .h(px(24.))
        .px(px(8.))
        .flex()
        .flex_none()
        .items_center()
        .text_size(px(11.))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(ink))
        .bg(ca(hex, 0.1))
        .border_1()
        .border_color(ca(hex, 0.35))
        .child(text.into())
}

/// A search folder on a raised strip, with its status glyph when given.
pub fn pill(text: impl Into<SharedString>, state: Option<Status>) -> impl IntoElement {
    div()
        .h(px(28.))
        .px(px(10.))
        .flex()
        .flex_none()
        .items_center()
        .gap(px(8.))
        .bg(c(theme::RAISED))
        .border_1()
        .border_color(c(theme::LINE))
        .when_some(state, |d, s| d.child(status(s)))
        .child(mono(text))
}
