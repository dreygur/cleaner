use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Role,
    StatefulInteractiveElement, Styled, div, px,
};

use super::chrome::{card, line_row};
use crate::root::{Root, act};
use crate::theme::{self, c, ca};
use crate::view::{self, ConfirmView};
use crate::widgets::{Button, Kind};

const DIALOG_W: f32 = 560.;
const LIST_MAX_H: f32 = 260.;

/// The permanent delete dialog over a dimmed review.
pub fn confirm(m: &ConfirmView, cx: &mut Context<Root>) -> impl IntoElement {
    let dialog = div()
        .id("confirm")
        .role(Role::AlertDialog)
        .aria_label(m.title.clone())
        .w(px(DIALOG_W))
        .p(px(24.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .bg(c(theme::SURFACE))
        .border_1()
        .border_color(c(theme::LINE_STRONG))
        // Clicks inside the dialog stay inside it.
        .on_click(|_, _, cx| cx.stop_propagation())
        .child(
            div()
                .text_size(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(m.title.clone()),
        )
        .child(div().text_color(c(theme::TEXT_2)).child(m.body.clone()))
        .child(
            card().child(
                div()
                    .id("confirm-rows")
                    .max_h(px(LIST_MAX_H))
                    .overflow_y_scroll()
                    .flex()
                    .flex_col()
                    .children(m.rows.iter().map(|r| {
                        let note = if r.command {
                            format!("{} {}", r.note, r.regen)
                        } else {
                            r.regen.clone()
                        };
                        line_row(None, &r.name, &r.slug, &note, &r.size, theme::TEXT)
                    })),
            ),
        )
        .child(
            div()
                .text_size(px(12.5))
                .text_color(c(theme::TEXT_3))
                .child(view::CONFIRM_NOTE),
        )
        .child(
            div()
                .flex()
                .justify_end()
                .gap(px(10.))
                .child(
                    Button::new("confirm-back", view::BACK, Kind::Secondary)
                        .on_press(act(cx, |r| r.app.back_to_review())),
                )
                .child(
                    Button::new("confirm-delete", m.delete_label.clone(), Kind::Danger)
                        .on_press(act(cx, |r| r.confirm())),
                ),
        );
    div()
        .absolute()
        .inset_0()
        .occlude()
        .flex()
        .items_center()
        .justify_center()
        .bg(ca(theme::CANVAS, 0.72))
        .child(dialog)
}
