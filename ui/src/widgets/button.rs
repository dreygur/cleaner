use std::rc::Rc;

use gpui::{
    AccessibleAction, App, ElementId, FocusHandle, FontWeight, Hsla, InteractiveElement,
    IntoElement, KeyDownEvent, ParentElement, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::FluentBuilder, px,
};

use super::Act;
use super::glyph::{Glyph, glyph};
use crate::theme::{self, BUTTON_H, c};

/// Keys that press a focused button.
const PRESS_KEYS: [&str; 2] = ["space", "enter"];
/// Glyph size inside an icon button.
const ICON: f32 = 18.;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Primary,
    Secondary,
    Danger,
    Ghost,
}

/// Fill, border, text, hover fill and hover border of a kind.
fn colors(kind: Kind) -> (Hsla, Hsla, Hsla, Hsla, Hsla) {
    let clear = gpui::transparent_black();
    match kind {
        Kind::Primary => (
            c(theme::TEXT),
            c(theme::TEXT),
            c(theme::CANVAS),
            c(theme::HOVER_PRIMARY),
            c(theme::HOVER_PRIMARY),
        ),
        Kind::Secondary => (
            c(theme::RAISED),
            c(theme::LINE_STRONG),
            c(theme::TEXT),
            c(theme::HOVER_SECONDARY),
            c(theme::HOVER_SECONDARY_LINE),
        ),
        Kind::Danger => (
            clear,
            c(theme::DANGER),
            c(theme::DANGER_TEXT),
            theme::ca(theme::DANGER, 0.12),
            c(theme::DANGER),
        ),
        Kind::Ghost => (
            clear,
            clear,
            c(theme::TEXT_2),
            c(theme::HOVER_GHOST),
            c(theme::HOVER_GHOST),
        ),
    }
}

/// A 36px button. Tab reaches it; Space or Enter presses it.
#[derive(IntoElement)]
pub struct Button {
    id: ElementId,
    label: SharedString,
    kind: Kind,
    disabled: bool,
    icon: Option<Glyph>,
    on_press: Option<Act>,
}

impl Button {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>, kind: Kind) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            kind,
            disabled: false,
            icon: None,
            on_press: None,
        }
    }

    /// A square ghost button showing a glyph instead of a label. The label
    /// is still what a screen reader announces.
    pub fn icon(id: impl Into<ElementId>, glyph: Glyph, label: impl Into<SharedString>) -> Self {
        Self {
            icon: Some(glyph),
            ..Self::new(id, label, Kind::Ghost)
        }
    }

    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    pub fn on_press(mut self, act: Act) -> Self {
        self.on_press = Some(act);
        self
    }
}

impl RenderOnce for Button {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let focus: FocusHandle = window
            .use_keyed_state(self.id.clone(), cx, |_, cx| {
                cx.focus_handle().tab_stop(true)
            })
            .read(cx)
            .clone();
        let (fill, line, text, hover_fill, hover_line) = colors(self.kind);
        let selector = self.id.to_string();
        let act = self.on_press.filter(|_| !self.disabled);

        div()
            .id(self.id)
            .debug_selector(|| selector)
            .role(Role::Button)
            .aria_label(self.label.clone())
            .track_focus(&focus)
            .h(px(BUTTON_H))
            .map(|d| {
                if self.icon.is_some() {
                    d.w(px(BUTTON_H))
                } else {
                    d.px(px(12.))
                }
            })
            .flex()
            .flex_none()
            .items_center()
            .justify_center()
            .text_size(px(13.))
            .font_weight(FontWeight::MEDIUM)
            .border_1()
            .map(|d| {
                if self.disabled {
                    d.bg(c(theme::DISABLED))
                        .border_color(c(theme::LINE))
                        .text_color(c(theme::TEXT_3))
                } else {
                    d.bg(fill).border_color(line).text_color(text)
                }
            })
            .focus_visible(|s| s.border_color(c(theme::INFO)))
            .when_some(act, |d, act| {
                let key_act = Rc::clone(&act);
                let spoken_act = Rc::clone(&act);
                d.cursor_pointer()
                    .hover(move |s| s.bg(hover_fill).border_color(hover_line))
                    .on_click(move |_, window, cx| {
                        cx.stop_propagation();
                        act(window, cx);
                    })
                    .on_key_down(move |e: &KeyDownEvent, window, cx| {
                        if PRESS_KEYS.contains(&e.keystroke.key.as_str()) {
                            cx.stop_propagation();
                            key_act(window, cx);
                        }
                    })
                    .on_a11y_action(AccessibleAction::Click, move |_, window, cx| {
                        spoken_act(window, cx)
                    })
            })
            .map(|d| match self.icon {
                Some(g) => d.child(glyph(g, ICON, theme::TEXT_2)),
                None => d.child(self.label),
            })
    }
}
