use gpui::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};

use super::chrome::card;
use crate::root::{Root, act, act_cx};
use crate::theme::{self, Mode, c, gutter};
use crate::view::{self, FolderRow, Seg, SettingsView};
use crate::widgets::{Button, Kind, Segment, Switch, mono, overline, segmented, segs};

const COLUMN_W: f32 = 760.;

fn folder_row(r: &FolderRow, i: usize, cx: &mut Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .h(px(56.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .child(Switch::new(
            ("root", i),
            r.on,
            r.path.clone(),
            act(cx, move |root| root.toggle_root(i)),
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(mono(r.path.clone()).truncate())
                .child(
                    div()
                        .text_size(px(12.5))
                        .text_color(c(theme::TEXT_3))
                        .child(r.note.clone()),
                ),
        )
}

fn keep_row(k: &str, i: usize, cx: &mut Context<Root>) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .h(px(48.))
        .pl(px(16.))
        .pr(px(6.))
        .flex()
        .items_center()
        .justify_between()
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .child(mono(k.to_string()).truncate())
        .child(
            Button::new(("remove-keep", i), view::REMOVE, Kind::Ghost)
                .on_press(act(cx, move |r| r.remove_keep(i))),
        )
}

/// Ids of the palette choices, in `Mode::ALL` order.
const THEME_IDS: [&str; 3] = ["theme-system", "theme-light", "theme-dark"];

/// The System, Light and Dark switch with a line on what System means.
fn appearance(current: Mode, cx: &mut Context<Root>) -> impl IntoElement + use<> {
    let options = Mode::ALL
        .into_iter()
        .zip(THEME_IDS)
        .map(|(mode, id)| Segment {
            id,
            label: view::theme_label(mode),
            on: mode == current,
            act: act(cx, move |r| r.set_theme(mode)),
        })
        .collect();
    card().child(
        div()
            .px(px(16.))
            .py(px(12.))
            .flex()
            .items_center()
            .gap(px(12.))
            .child(
                div()
                    .flex_1()
                    .text_size(px(12.5))
                    .text_color(c(theme::TEXT_3))
                    .child(view::APPEARANCE_NOTE),
            )
            .child(segmented(options)),
    )
}

pub fn settings(v: &SettingsView, theme: Mode, cx: &mut Context<Root>) -> impl IntoElement {
    let lead = [
        Seg {
            text: view::WHERE_LEAD.into(),
            code: false,
        },
        Seg {
            text: view::CONFIG_FILE.into(),
            code: true,
        },
        Seg {
            text: view::WHERE_TAIL.into(),
            code: false,
        },
    ];
    let roots = card()
        .children(
            v.roots
                .iter()
                .enumerate()
                .map(|(i, r)| folder_row(r, i, cx)),
        )
        .child(
            div()
                .px(px(16.))
                .py(px(12.))
                .flex()
                .items_center()
                .gap(px(12.))
                .child(
                    div()
                        .flex_1()
                        .text_size(px(12.5))
                        .text_color(c(theme::TEXT_3))
                        .child(view::NEVER_SEARCHED),
                )
                .child(
                    Button::new("add-folder", view::ADD_FOLDER, Kind::Secondary)
                        .on_press(act_cx(cx, |r, cx| r.add_folder(cx))),
                ),
        );
    let keep_head = div()
        .flex()
        .items_baseline()
        .gap(px(10.))
        .child(div().font_weight(FontWeight::SEMIBOLD).child(format!(
            "{} · {}",
            view::ALWAYS_KEEP,
            v.keep.len()
        )))
        .child(
            div()
                .text_size(px(12.5))
                .text_color(c(theme::TEXT_3))
                .child(view::NEVER_OFFERED),
        );
    let mut column = div()
        .w(px(COLUMN_W))
        .mx_auto()
        .py(px(28.))
        .flex()
        .flex_col()
        .gap(px(16.))
        .child(
            div()
                .text_size(px(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(view::WHERE_TITLE),
        )
        .child(div().text_color(c(theme::TEXT_2)).child(segs(&lead)))
        .child(overline(view::SEARCH_FOLDERS))
        .child(roots)
        .child(keep_head);
    if !v.keep.is_empty() {
        column = column
            .child(card().children(v.keep.iter().enumerate().map(|(i, k)| keep_row(k, i, cx))));
    }
    column = column.child(
        div()
            .px(px(16.))
            .py(px(12.))
            .bg(c(theme::RAISED))
            .border_1()
            .border_color(c(theme::LINE))
            .text_size(px(12.5))
            .text_color(c(theme::TEXT_3))
            .child(view::LOCKED),
    );
    // Last, since the lead above is about the folders: the palette applies
    // at once and is kept apart from the engine config.
    column = column
        .child(overline(view::APPEARANCE))
        .child(appearance(theme, cx));
    div()
        .id("settings")
        .size_full()
        .overflow_y_scroll()
        .px(gutter())
        .child(column)
}
