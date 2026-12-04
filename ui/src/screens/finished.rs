use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use super::chrome::{Free, Lead, card, footer, head, line_row, list_top, note};
use crate::root::{Root, act, act_cx};
use crate::theme::{self, MONO, c, gutter};
use crate::view::{self, FailRow, FinishedView};
use crate::widgets::{Button, Kind, Status, TagKind, mono, overline, segs, status, tag};

const COLUMN_W: f32 = 640.;

fn fail_row(f: &FailRow, i: usize, cx: &mut Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .px(px(16.))
        .py(px(14.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .child(status(Status::Failed))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(6.))
                .child(mono(f.path.clone()).truncate())
                .child(
                    div()
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .child(tag(f.reason.clone(), TagKind::Bad))
                        .child(
                            div()
                                .text_size(px(12.5))
                                .text_color(c(theme::TEXT_2))
                                .child(f.detail.clone()),
                        ),
                ),
        )
        .child(
            div()
                .font_family(MONO)
                .text_size(px(13.))
                .child(f.size.clone()),
        )
        .child(
            Button::new(("show", i), view::SHOW_IN_FINDER, Kind::Ghost)
                .on_press(act_cx(cx, move |r, cx| r.show(i, cx))),
        )
}

/// Everything deleted: a centered summary with the next steps.
fn done(v: &FinishedView, cx: &mut Context<Root>) -> impl IntoElement {
    let free = div()
        .flex()
        .items_end()
        .gap(px(20.))
        .px(px(16.))
        .py(px(12.))
        .bg(c(theme::SURFACE))
        .border_1()
        .border_color(c(theme::LINE))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(overline(view::FREE_BEFORE))
                .child(mono(v.before.clone()).text_size(px(20.))),
        )
        .child(div().pb(px(2.)).text_color(c(theme::TEXT_3)).child("→"))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(overline(view::FREE_NOW))
                .child(
                    mono(v.now.clone())
                        .text_size(px(20.))
                        .text_color(c(theme::ALIVE)),
                ),
        );
    let rows = card().w_full().children(v.rows.iter().map(|r| {
        line_row(
            Some(Status::Done),
            &r.name,
            &r.slug,
            &r.note,
            &r.size,
            theme::ALIVE,
        )
    }));
    div().id("done").size_full().overflow_y_scroll().child(
        div()
            .w(px(COLUMN_W))
            .mx_auto()
            .py(px(40.))
            .flex()
            .flex_col()
            .items_center()
            .gap(px(20.))
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .child(status(Status::Done))
                    .child(overline(view::DONE)),
            )
            .child(
                div()
                    .font_family(MONO)
                    .text_size(px(40.))
                    .font_weight(FontWeight::SEMIBOLD)
                    .child(v.freed.clone()),
            )
            .child(
                div()
                    .text_size(px(15.))
                    .text_color(c(theme::TEXT_2))
                    .child(v.from.clone()),
            )
            .child(free)
            .child(rows)
            .when(!v.hint.is_empty(), |d| {
                d.child(
                    div()
                        .text_size(px(13.))
                        .text_color(c(theme::TEXT_3))
                        .child(segs(&v.hint)),
                )
            })
            .child(
                div()
                    .flex()
                    .gap(px(10.))
                    .child(
                        Button::new("scan-again", view::SCAN_AGAIN, Kind::Primary)
                            .on_press(act(cx, |r| r.rescan())),
                    )
                    .child(
                        Button::new("quit", view::QUIT, Kind::Secondary)
                            .on_press(std::rc::Rc::new(|_, cx| cx.quit())),
                    ),
            ),
    )
}

/// Some folders failed: the failures first, then what was deleted.
fn partial(v: &FinishedView, cx: &mut Context<Root>) -> impl IntoElement {
    let free = Free {
        a_label: view::FREE_BEFORE,
        a: v.before.clone(),
        a_up: false,
        b: Some((view::FREE_NOW, v.now.clone())),
    };
    let failures = card()
        .flex_none()
        .child(
            list_top(
                format!("{}{}", view::NOT_DELETED, v.failures.len()),
                theme::DANGER_TEXT,
            )
            .font_weight(FontWeight::SEMIBOLD),
        )
        .children(
            v.failures
                .iter()
                .enumerate()
                .map(|(i, f)| fail_row(f, i, cx)),
        );
    let deleted = card()
        .flex_none()
        .child(list_top(v.deleted_title.clone(), theme::TEXT_3))
        .children(v.rows.iter().map(|r| {
            line_row(
                Some(Status::Done),
                &r.name,
                &r.slug,
                &r.note,
                &r.size,
                theme::ALIVE,
            )
        }));
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head(
            Lead::Tag(view::WITH_ERRORS, TagKind::Warn),
            "",
            &v.freed,
            &v.from,
            &v.lede,
            free,
        ))
        .child(
            div()
                .id("partial")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .px(gutter())
                .pb(px(20.))
                .flex()
                .flex_col()
                .gap(px(16.))
                .child(failures)
                .child(deleted),
        )
        .child(
            footer()
                .child(note(view::RETRY_NOTE))
                .child(
                    Button::new("scan-again", view::SCAN_AGAIN, Kind::Secondary)
                        .on_press(act(cx, |r| r.rescan())),
                )
                .child(
                    Button::new("retry", v.retry_label.clone(), Kind::Primary)
                        .on_press(act(cx, |r| r.retry())),
                ),
        )
}

pub fn finished(v: &FinishedView, cx: &mut Context<Root>) -> gpui::AnyElement {
    if v.failures.is_empty() {
        done(v, cx).into_any_element()
    } else {
        partial(v, cx).into_any_element()
    }
}
