use gpui::{
    FontWeight, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};

use super::Act;
use crate::theme::{self, c};

/// One choice of a segmented control.
pub struct Segment {
    /// Element id and test selector.
    pub id: &'static str,
    pub label: &'static str,
    pub on: bool,
    pub act: Act,
}

/// A row of choices where exactly one is on, like the sort switch.
pub fn segmented(options: Vec<Segment>) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .p(px(2.))
        .border_1()
        .border_color(c(theme::LINE))
        .children(options.into_iter().map(|s| {
            let act = s.act;
            let id = s.id;
            div()
                .id(id)
                .debug_selector(move || id.to_string())
                .h(px(28.))
                .px(px(10.))
                .flex()
                .items_center()
                .text_size(px(12.5))
                .font_weight(FontWeight::MEDIUM)
                .cursor_pointer()
                .text_color(c(if s.on { theme::TEXT } else { theme::TEXT_3 }))
                .when(s.on, |d| d.bg(c(theme::RAISED)))
                .on_click(move |_, window, cx| act(window, cx))
                .child(s.label)
        }))
}
