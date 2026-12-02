use gpui::{Context, FontWeight, IntoElement, ParentElement, Styled, div, px};

use super::chrome::card;
use crate::root::{Root, act};
use crate::theme::{self, MONO, c, ca};
use crate::view::{self, NothingView};
use crate::widgets::{Button, Kind, overline, pill};

const CARD_W: f32 = 560.;

pub fn nothing(v: &NothingView, cx: &mut Context<Root>) -> impl IntoElement {
    let mark = div()
        .size(px(48.))
        .flex()
        .items_center()
        .justify_center()
        .bg(ca(theme::ALIVE, 0.14))
        .border_1()
        .border_color(ca(theme::ALIVE, 0.35))
        .child(div().size(px(16.)).bg(c(theme::ALIVE)));
    let free = div()
        .font_family(MONO)
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(c(theme::TEXT))
        .child(v.free.clone());
    let lead = div()
        .flex()
        .flex_col()
        .items_center()
        .gap(px(4.))
        .text_color(c(theme::TEXT_2))
        .child(view::NOTHING_LEAD)
        .child(
            div()
                .flex()
                .items_baseline()
                .child(view::NOTHING_DISK)
                .child(free)
                .child(view::NOTHING_TAIL),
        );
    let places = card()
        .w(px(CARD_W))
        .p(px(20.))
        .gap(px(12.))
        .child(overline(view::SEARCHED))
        .child(
            div()
                .flex()
                .flex_wrap()
                .gap(px(8.))
                .children(v.roots.iter().map(|r| pill(r.path.clone(), None))),
        )
        .child(div().h(px(1.)).bg(c(theme::DIVIDER)))
        .child(overline(view::SKIPPED))
        .child(
            div()
                .text_size(px(13.))
                .text_color(c(theme::TEXT_3))
                .child(view::SKIPPED_TEXT),
        );
    div()
        .size_full()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(20.))
        .child(mark)
        .child(
            div()
                .text_size(px(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(view::NOTHING_TITLE),
        )
        .child(lead)
        .child(places)
        .child(
            div()
                .flex()
                .gap(px(10.))
                .child(
                    Button::new("rescan", view::RESCAN, Kind::Primary)
                        .on_press(act(cx, |r| r.rescan())),
                )
                .child(
                    Button::new("change-folders", view::CHANGE_FOLDERS, Kind::Secondary)
                        .on_press(act(cx, |r| r.app.open_settings())),
                ),
        )
}
