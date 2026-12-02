use std::rc::Rc;

use gpui::{
    App, ElementId, FocusHandle, InteractiveElement, IntoElement, KeyDownEvent, ParentElement,
    RenderOnce, StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::Act;
use super::glyph::{Glyph, glyph};
use crate::state::Check;
use crate::theme::{self, c};

const SPACE: &str = "space";
const BOX: f32 = 16.;

/// Click and Space run `act`; the element keeps its focus handle across
/// frames under `id`.
fn toggling(
    id: ElementId,
    act: Act,
    window: &mut Window,
    cx: &mut App,
) -> gpui::Stateful<gpui::Div> {
    let focus: FocusHandle = window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle().tab_stop(true))
        .read(cx)
        .clone();
    let key_act = Rc::clone(&act);
    let selector = id.to_string();
    div()
        .id(id)
        .debug_selector(|| selector)
        .track_focus(&focus)
        .flex_none()
        .cursor_pointer()
        .on_click(move |_, window, cx| {
            cx.stop_propagation();
            act(window, cx);
        })
        .on_key_down(move |e: &KeyDownEvent, window, cx| {
            if e.keystroke.key == SPACE {
                cx.stop_propagation();
                key_act(window, cx);
            }
        })
}

/// 16px square box: empty, ticked, or a bar when some of a group is picked.
#[derive(IntoElement)]
pub struct Checkbox {
    id: ElementId,
    value: Check,
    act: Act,
}

impl Checkbox {
    pub fn new(id: impl Into<ElementId>, value: Check, act: Act) -> Self {
        Self {
            id: id.into(),
            value,
            act,
        }
    }
}

impl RenderOnce for Checkbox {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.value != Check::None;
        toggling(self.id, self.act, window, cx)
            .size(px(BOX))
            .flex()
            .items_center()
            .justify_center()
            .border_1()
            .border_color(c(if on { theme::INFO } else { theme::LINE_STRONG }))
            .bg(c(if on { theme::INFO } else { theme::INSET }))
            .focus_visible(|s| s.border_color(c(theme::TEXT)))
            .when(self.value == Check::All, |d| {
                d.child(glyph(Glyph::Tick, 12., theme::CANVAS))
            })
            .when(self.value == Check::Some, |d| {
                d.child(div().w(px(8.)).h(px(2.)).bg(c(theme::CANVAS)))
            })
    }
}

/// Square track with a square knob, on to the right.
#[derive(IntoElement)]
pub struct Switch {
    id: ElementId,
    on: bool,
    act: Act,
}

impl Switch {
    pub fn new(id: impl Into<ElementId>, on: bool, act: Act) -> Self {
        Self {
            id: id.into(),
            on,
            act,
        }
    }
}

impl RenderOnce for Switch {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let on = self.on;
        toggling(self.id, self.act, window, cx)
            .w(px(30.))
            .h(px(16.))
            .p(px(2.))
            .flex()
            .items_center()
            .when(on, |d| d.justify_end())
            .border_1()
            .border_color(c(if on { theme::INFO } else { theme::LINE_STRONG }))
            .bg(c(if on { theme::INFO } else { theme::TRACK }))
            .focus_visible(|s| s.border_color(c(theme::TEXT)))
            .child(
                div()
                    .size(px(10.))
                    .bg(c(if on { theme::CANVAS } else { theme::TEXT_3 })),
            )
    }
}
