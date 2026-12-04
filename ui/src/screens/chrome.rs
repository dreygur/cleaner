//! Parts every screen shares: the title bar, the page head, cards, list
//! headers, group rows and the footer.

use gpui::{
    AccessibleAction, AnyElement, Context, Div, FontWeight, InteractiveElement, IntoElement,
    MouseButton, ParentElement, Role, SharedString, StatefulInteractiveElement, Styled, div,
    prelude::FluentBuilder, px,
};

use crate::root::{Root, act};
use crate::state::{Check, Screen};
use crate::theme::{self, FOOT_H, MONO, TITLE_H, Token, c, gutter};
use crate::view::{self, GroupRow, TargetRow};
use crate::widgets::{
    Button, Checkbox, Glyph, Kind, Status, TagKind, chevron, code, mono, overline, size_bar,
    status, tag,
};

/// Width of the size bar column in group rows.
const BAR_W: f32 = 180.;
/// Width of the size column in rows.
const SIZE_W: f32 = 92.;

/// The app drawn title bar: the title centered between the traffic lights
/// and Settings or Back on the right, then the window controls when the app
/// draws its own frame. Dragging it moves the window.
pub fn title_bar(
    screen: Screen,
    controls: Option<AnyElement>,
    cx: &mut Context<Root>,
) -> impl IntoElement {
    let menu = controls.is_some();
    let title = if screen == Screen::Settings {
        view::SETTINGS
    } else {
        view::APP_TITLE
    };
    let right: Option<AnyElement> = match screen {
        Screen::Settings => Some(
            Button::new("back", view::BACK_TO_RESULTS, Kind::Ghost)
                .on_press(act(cx, |r| r.app.close_settings()))
                .into_any_element(),
        ),
        Screen::Scanning | Screen::Nothing | Screen::Review => Some(
            Button::icon("settings", Glyph::Sliders, view::SETTINGS)
                .on_press(act(cx, |r| r.app.open_settings()))
                .into_any_element(),
        ),
        _ => None,
    };
    div()
        .id("title-bar")
        .relative()
        .flex_none()
        .h(px(TITLE_H))
        .flex()
        .items_center()
        .pr(px(4.))
        .bg(c(theme::SURFACE))
        .border_b_1()
        .border_color(c(theme::LINE))
        .on_mouse_down(MouseButton::Left, |e, window, _| {
            if e.click_count == 2 {
                window.titlebar_double_click();
            } else {
                window.start_window_move();
            }
        })
        .when(menu, |d| {
            d.on_mouse_down(MouseButton::Right, |e, window, _| {
                window.show_window_menu(e.position)
            })
        })
        .child(
            div()
                .absolute()
                .inset_0()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(13.))
                .font_weight(FontWeight::MEDIUM)
                .text_color(c(theme::TEXT_2))
                .child(title),
        )
        .child(div().flex_1())
        .children(right.into_iter().chain(controls).map(|r| {
            div()
                .relative()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(r)
        }))
}

/// What leads the eyebrow line.
pub enum Lead {
    Spin,
    Tag(&'static str, TagKind),
}

/// One or two free space figures, the second after an arrow.
pub struct Free {
    pub a_label: &'static str,
    pub a: String,
    pub a_up: bool,
    pub b: Option<(&'static str, String)>,
}

fn figure(label: &'static str, value: String, up: bool) -> Div {
    div()
        .flex()
        .flex_col()
        .gap(px(4.))
        .child(overline(label))
        .child(
            div()
                .font_family(MONO)
                .text_size(px(20.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(c(if up { theme::ALIVE } else { theme::TEXT }))
                .child(value),
        )
}

fn free_card(f: Free) -> impl IntoElement {
    div()
        .flex()
        .flex_none()
        .items_end()
        .gap(px(20.))
        .px(px(16.))
        .py(px(12.))
        .bg(c(theme::SURFACE))
        .border_1()
        .border_color(c(theme::LINE))
        .child(figure(f.a_label, f.a, f.a_up))
        .when_some(f.b, |d, (label, value)| {
            d.child(div().pb(px(2.)).text_color(c(theme::TEXT_3)).child("→"))
                .child(figure(label, value, true))
        })
}

/// Page head: eyebrow, the big figure with its caption, an optional lede,
/// and the free space card on the right.
pub fn head(
    lead: Lead,
    eyebrow: &str,
    big: &str,
    small: &str,
    lede: &str,
    free: Free,
) -> impl IntoElement + use<> {
    let eyebrow_line = div()
        .flex()
        .items_center()
        .gap(px(10.))
        .map(|d| match lead {
            Lead::Spin => d.child(status(Status::Working)),
            Lead::Tag(text, kind) => d.child(tag(text, kind)),
        })
        .when(!eyebrow.is_empty(), |d| {
            d.child(overline(eyebrow.to_string()))
        });
    let figure = div()
        .flex()
        .items_baseline()
        .gap(px(10.))
        .child(
            div()
                .font_family(MONO)
                .text_size(px(28.))
                .font_weight(FontWeight::SEMIBOLD)
                .child(big.to_string()),
        )
        .child(
            div()
                .text_size(px(15.))
                .text_color(c(theme::TEXT_2))
                .child(small.to_string()),
        );
    div()
        .flex_none()
        .flex()
        .items_end()
        .justify_between()
        .gap(px(24.))
        .px(gutter())
        .pt(px(24.))
        .pb(px(20.))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(10.))
                .min_w_0()
                .child(eyebrow_line)
                .child(figure)
                .when(!lede.is_empty(), |d| {
                    d.child(div().text_color(c(theme::TEXT_2)).child(lede.to_string()))
                }),
        )
        .child(free_card(free))
}

/// A bordered surface block; `id` makes it scroll.
pub fn card() -> Div {
    div()
        .flex()
        .flex_col()
        .bg(c(theme::SURFACE))
        .border_1()
        .border_color(c(theme::LINE))
}

/// Header strip of a list card: muted text left, extras right.
pub fn list_top(left: impl Into<SharedString>, ink: Token) -> Div {
    div()
        .flex_none()
        .h(px(44.))
        .px(px(16.))
        .flex()
        .items_center()
        .justify_between()
        .gap(px(12.))
        .border_b_1()
        .border_color(c(theme::LINE))
        .text_size(px(12.5))
        .text_color(c(ink))
        .child(left.into())
}

/// Bottom bar with its children spread left to right.
pub fn footer() -> Div {
    div()
        .flex_none()
        .h(px(FOOT_H))
        .px(gutter())
        .flex()
        .items_center()
        .gap(px(12.))
        .bg(c(theme::SURFACE))
        .border_t_1()
        .border_color(c(theme::LINE))
}

/// Muted footer text that takes the free width.
pub fn note(text: &'static str) -> Div {
    div()
        .flex_1()
        .text_size(px(13.))
        .text_color(c(theme::TEXT_3))
        .child(text)
}

/// Group or rule name, its mono id, and an optional warning tag.
pub fn name_line(name: &str, slug: &str, warn: &str) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .gap(px(8.))
        .min_w_0()
        .child(
            div()
                .font_weight(FontWeight::MEDIUM)
                .child(name.to_string()),
        )
        .child(
            mono(slug.to_string())
                .text_color(c(theme::TEXT_3))
                .text_size(px(12.)),
        )
        .when(!warn.is_empty(), |d| {
            d.child(tag(warn.to_string(), TagKind::Warn))
        })
}

/// "Rebuilds with `cmd`" or a plain sentence, plus a tail.
pub fn regen_note(regen: &str, command: bool, tail: &str) -> impl IntoElement + use<> {
    div()
        .flex()
        .items_center()
        .gap(px(6.))
        .text_size(px(12.5))
        .text_color(c(theme::TEXT_2))
        .when(command, |d| {
            d.child(view::REBUILDS_WITH)
                .child(code(regen.to_string()).text_color(c(theme::TEXT)))
        })
        .when(!command, |d| d.child(regen.to_string()))
        .when(!tail.is_empty(), |d| d.child(tail.to_string()))
}

fn size_cell(size: &str) -> Div {
    div()
        .w(px(SIZE_W))
        .flex_none()
        .flex()
        .justify_end()
        .font_family(MONO)
        .text_size(px(13.))
        .font_weight(FontWeight::SEMIBOLD)
        .child(size.to_string())
}

/// A group row. `selectable` adds the checkbox and the open toggle.
pub fn group(
    g: &GroupRow,
    i: usize,
    selectable: bool,
    cx: &mut Context<Root>,
) -> impl IntoElement + use<> {
    div()
        .id(("group", i))
        .debug_selector(move || format!("group-{i}"))
        .role(Role::Button)
        .aria_label(g.name.clone())
        .aria_expanded(g.open)
        .flex_none()
        .h(px(64.))
        .px(px(16.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .when(selectable, |d| {
            d.cursor_pointer()
                .hover(|s| s.bg(c(theme::HOVER_GHOST)))
                .on_click(cx.listener(move |root, _, _, cx| {
                    root.app.toggle_open(i);
                    cx.notify();
                }))
                .on_a11y_action(AccessibleAction::Click, {
                    let open = act(cx, move |r| r.app.toggle_open(i));
                    move |_, window, cx| open(window, cx)
                })
                .child(Checkbox::new(
                    ("group-check", i),
                    g.check,
                    g.name.clone(),
                    act(cx, move |r| r.app.toggle_group(i)),
                ))
        })
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(4.))
                .child(name_line(&g.name, &g.slug, &g.tag))
                .child(regen_note(&g.regen, g.command, &g.tail)),
        )
        .child(
            div()
                .w(px(BAR_W))
                .flex_none()
                .child(size_bar(g.bar, g.bar_sel)),
        )
        .child(size_cell(&g.size))
        .when(selectable, |d| d.child(chevron(g.open)))
}

/// One path inside an opened group.
pub fn target(
    t: &TargetRow,
    i: usize,
    j: usize,
    cx: &mut Context<Root>,
) -> impl IntoElement + use<> {
    let value = if t.checked { Check::All } else { Check::None };
    div()
        .flex_none()
        .h(px(44.))
        .pl(px(46.))
        .pr(px(16.))
        .flex()
        .items_center()
        .gap(px(14.))
        .bg(c(theme::INSET))
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .child(Checkbox::new(
            ("target", i * 10_000 + j),
            value,
            t.path.clone(),
            act(cx, move |r| r.app.toggle_target(i, j)),
        ))
        .child(mono(t.path.clone()).flex_1().min_w_0().truncate())
        .child(
            div()
                .w(px(BAR_W))
                .flex_none()
                .text_size(px(12.5))
                .text_color(c(if t.old { theme::WARN } else { theme::TEXT_3 }))
                .child(t.age.clone()),
        )
        .child(size_cell(&t.size))
        .child(div().w(px(16.)).flex_none())
}

/// A finished or listed line: status glyph, name, note and size.
pub fn line_row(
    mark: Option<Status>,
    name: &str,
    slug: &str,
    note: &str,
    size: &str,
    size_hex: Token,
) -> impl IntoElement + use<> {
    div()
        .flex_none()
        .min_h(px(48.))
        .px(px(16.))
        .py(px(10.))
        .flex()
        .items_center()
        .gap(px(14.))
        .border_b_1()
        .border_color(c(theme::DIVIDER))
        .when_some(mark, |d, s| d.child(status(s)))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.))
                .child(name_line(name, slug, ""))
                .when(!note.is_empty(), |d| {
                    d.child(
                        div()
                            .text_size(px(12.5))
                            .text_color(c(theme::TEXT_3))
                            .child(note.to_string()),
                    )
                }),
        )
        .child(size_cell(size).text_color(c(size_hex)))
}
