use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, prelude::FluentBuilder, px,
};

use super::chrome::{Free, Lead, card, footer, group, head, list_top, target};
use super::confirm::confirm;
use crate::root::{Root, act};
use crate::theme::{self, c, gutter};
use crate::view::{self, ReviewView};
use crate::widgets::{Button, Kind, Segment, TagKind, segmented};

/// The Size and Untouched sort switch.
fn sort_switch(untouched: bool, cx: &mut Context<Root>) -> impl IntoElement + use<> {
    segmented(vec![
        Segment {
            id: "sort-size",
            label: view::SORT_SIZE,
            on: !untouched,
            act: act(cx, |r| r.sort(false)),
        },
        Segment {
            id: "sort-untouched",
            label: view::SORT_UNTOUCHED,
            on: untouched,
            act: act(cx, |r| r.sort(true)),
        },
    ])
}

pub fn review(v: &ReviewView, cx: &mut Context<Root>) -> impl IntoElement {
    let free = Free {
        a_label: view::FREE_NOW,
        a: v.free.clone(),
        a_up: false,
        b: Some((view::AFTER_SELECTION, v.after.clone())),
    };
    let rows = v.groups.iter().enumerate().flat_map(|(i, g)| {
        let mut out = vec![group(g, i, true, cx).into_any_element()];
        if g.open {
            out.extend(
                g.targets
                    .iter()
                    .enumerate()
                    .map(|(j, t)| target(t, i, j, cx).into_any_element()),
            );
        }
        out
    });
    let rows: Vec<_> = rows.collect();
    let list = card()
        .flex_1()
        .min_h_0()
        .child(
            list_top(
                if v.untouched {
                    view::BY_AGE
                } else {
                    view::BY_SIZE
                },
                theme::TEXT_3,
            )
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .child(sort_switch(v.untouched, cx))
                    .child(
                        Button::new("select-safe", view::SELECT_SAFE, Kind::Ghost)
                            .on_press(act(cx, |r| r.app.select_safe())),
                    ),
            ),
        )
        .child(
            div()
                .id("groups")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .children(rows),
        );
    let counts = div()
        .flex_1()
        .flex()
        .items_baseline()
        .gap(px(6.))
        .text_size(px(13.))
        .child(
            div()
                .font_weight(FontWeight::SEMIBOLD)
                .child(v.folders.clone()),
        )
        .child(
            div()
                .text_color(c(theme::TEXT_3))
                .child(v.groups_text.clone()),
        );
    div()
        .relative()
        .size_full()
        .flex()
        .flex_col()
        .child(head(
            Lead::Tag(view::SCAN_COMPLETE, TagKind::Ok),
            &v.eyebrow,
            &v.total,
            view::CAN_BE_CLEARED,
            view::REVIEW_LEDE,
            free,
        ))
        .child(
            div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .px(gutter())
                .pb(px(20.))
                .child(list),
        )
        .child(
            footer()
                .child(
                    Button::new("clear", view::CLEAR, Kind::Ghost)
                        .on_press(act(cx, |r| r.app.clear())),
                )
                .child(counts)
                .child(
                    Button::new("scan-again", view::SCAN_AGAIN, Kind::Secondary)
                        .on_press(act(cx, |r| r.rescan())),
                )
                .child(
                    Button::new("delete", v.delete_label.clone(), Kind::Danger)
                        .disabled(!v.can_delete)
                        .on_press(act(cx, |r| r.app.open_confirm())),
                ),
        )
        .when_some(v.confirm.as_ref(), |d, m| d.child(confirm(m, cx)))
}
