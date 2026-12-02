use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, prelude::FluentBuilder, px,
};

use super::chrome::{Free, Lead, card, footer, head, list_top, name_line, note};
use crate::root::{Root, act};
use crate::theme::{self, MONO, c, gutter};
use crate::view::{self, DeletingView, Progress, ProgressRow};
use crate::widgets::{Button, Kind, Status, code, progress, status};

fn progress_row(r: &ProgressRow) -> impl IntoElement + use<> {
    let mark = match r.state {
        Progress::Done => Status::Done,
        Progress::Working => Status::Working,
        Progress::Waiting => Status::Waiting,
    };
    let active = r.state == Progress::Working;
    let detail = div()
        .flex()
        .items_center()
        .gap(px(4.))
        .text_size(px(12.5))
        .text_color(c(theme::TEXT_3))
        .child(r.note.clone())
        .when(!r.current.is_empty(), |d| {
            d.child(view::NOW_REMOVING)
                .child(code(r.current.clone()).truncate())
        });
    div()
        .flex_none()
        .px(px(16.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .child(status(mark))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(8.))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .child(name_line(&r.name, &r.slug, ""))
                        .child(
                            div()
                                .font_family(MONO)
                                .text_size(px(13.))
                                .child(r.size.clone()),
                        ),
                )
                .when(active, |d| d.child(progress(r.progress, 6., theme::ALIVE)))
                .child(detail),
        )
}

pub fn deleting(v: &DeletingView, cx: &mut Context<Root>) -> impl IntoElement {
    let free = Free {
        a_label: view::FREE_NOW,
        a: v.free.clone(),
        a_up: true,
        b: None,
    };
    let list = card()
        .flex_1()
        .min_h_0()
        .child(list_top(view::BY_GROUP, theme::TEXT_3).child(v.meta.clone()))
        .child(
            div()
                .id("progress")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .children(v.rows.iter().map(progress_row)),
        );
    let label = if v.stopping {
        view::STOPPING
    } else {
        view::STOP
    };
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head(
            Lead::Spin,
            view::DELETING,
            &v.freed,
            &v.of,
            view::DELETING_LEDE,
            free,
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .gap(px(16.))
                .px(gutter())
                .pb(px(20.))
                .child(progress(v.progress, 8., theme::ALIVE))
                .child(list),
        )
        .child(
            footer().child(note(view::DELETE_NOTE)).child(
                Button::new("stop", label, Kind::Secondary)
                    .disabled(v.stopping)
                    .on_press(act(cx, |r| r.stop())),
            ),
        )
}
