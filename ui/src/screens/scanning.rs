use gpui::{
    Context, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement, Styled,
    div, px,
};

use super::chrome::{Free, Lead, card, footer, group, head, list_top, note};
use crate::root::{Root, act};
use crate::theme::{self, c, gutter};
use crate::view::{self, ScanningView};
use crate::widgets::{Button, Kind, Status, overline, pill, progress, skeleton};

/// Placeholder row for a rule still being measured; the first is brighter.
fn skeleton_row(i: usize) -> impl IntoElement {
    let wide = i == 0;
    div()
        .flex_none()
        .h(px(64.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(14.))
        .opacity(if wide { 0.8 } else { 0.5 })
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .child(
            div()
                .flex_1()
                .flex()
                .flex_col()
                .gap(px(10.))
                .child(skeleton(if wide { 180. } else { 140. }, 12.))
                .child(skeleton(if wide { 260. } else { 210. }, 9.)),
        )
        .child(skeleton(if wide { 60. } else { 50. }, 12.))
}

pub fn scanning(v: &ScanningView, cx: &mut Context<Root>) -> impl IntoElement {
    let free = Free {
        a_label: view::FREE_NOW,
        a: v.free.clone(),
        a_up: false,
        b: None,
    };
    let search = card()
        .flex_none()
        .p(px(20.))
        .gap(px(16.))
        .child(progress(v.progress, 8., theme::INFO))
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_center()
                .gap(px(10.))
                .child(overline(view::SEARCHING))
                .children(v.roots.iter().map(|r| {
                    pill(
                        r.path.clone(),
                        Some(if r.done {
                            Status::Done
                        } else {
                            Status::Working
                        }),
                    )
                })),
        );
    let list = card()
        .flex_1()
        .min_h_0()
        .child(list_top(view::GROUPS_FOUND, theme::TEXT_3).child(v.measured.clone()))
        .child(
            div()
                .id("found")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col()
                .children(
                    v.groups
                        .iter()
                        .enumerate()
                        .map(|(i, g)| group(g, i, false, cx)),
                )
                .children((0..v.skeletons).map(skeleton_row)),
        );
    div()
        .size_full()
        .flex()
        .flex_col()
        .child(head(
            Lead::Spin,
            view::SCANNING,
            &v.found,
            view::FOUND_SO_FAR,
            &v.lede,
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
                .child(search)
                .child(list),
        )
        .child(
            footer().child(note(view::SCAN_TAKES)).child(
                Button::new("cancel", view::CANCEL, Kind::Secondary)
                    .on_press(act(cx, |r| r.cancel_scan())),
            ),
        )
}
