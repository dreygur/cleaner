//! The window frame when the compositor leaves decorations to the app, as
//! on Linux. The title bar gains minimize, maximize and close, and a thin
//! band along each free edge resizes the window. macOS draws its own
//! traffic lights, so none of this shows there.
//!
//!   ┌ corner ─────── top ─────── corner ┐
//!   left        title bar  [_][□][×]  right
//!   └ corner ────── bottom ───── corner ┘

use std::rc::Rc;

use gpui::{
    AnyElement, CursorStyle, Decorations, InteractiveElement, IntoElement, MouseButton,
    ParentElement, ResizeEdge, Styled, Tiling, Window, div, prelude::FluentBuilder, px,
};

use crate::widgets::{Act, Button, Glyph};

/// Width of the resize band inside each edge.
const EDGE: f32 = 5.;
/// Side of the square resize handle in each corner.
const CORNER: f32 = 12.;

const MINIMIZE: &str = "Minimize";
const MAXIMIZE: &str = "Maximize";
const CLOSE: &str = "Close";

/// Tiling for a window that draws its own frame, or None when the
/// compositor or the OS draws it.
pub fn client(window: &Window) -> Option<Tiling> {
    match window.window_decorations() {
        Decorations::Client { tiling } => Some(tiling),
        Decorations::Server => None,
    }
}

fn press(f: fn(&mut Window)) -> Act {
    Rc::new(move |window: &mut Window, _| f(window))
}

/// Minimize, maximize and close, for the right end of the title bar.
pub fn controls(window: &Window) -> impl IntoElement {
    let can = window.window_controls();
    div()
        .flex()
        .items_center()
        .when(can.minimize, |d| {
            d.child(
                Button::icon("minimize", Glyph::Minimize, MINIMIZE)
                    .on_press(press(|w| w.minimize_window())),
            )
        })
        .when(can.maximize, |d| {
            d.child(
                Button::icon("maximize", Glyph::Maximize, MAXIMIZE)
                    .on_press(press(|w| w.zoom_window())),
            )
        })
        .child(Button::icon("close", Glyph::Cross, CLOSE).on_press(press(|w| w.remove_window())))
}

fn handle(edge: ResizeEdge, cursor: CursorStyle) -> gpui::Div {
    div()
        .absolute()
        .cursor(cursor)
        .on_mouse_down(MouseButton::Left, move |_, window, cx| {
            cx.stop_propagation();
            window.start_window_resize(edge);
        })
}

/// Resize handles over the edges that are not tiled against the screen or
/// another window. A fully tiled or maximized window gets none.
pub fn resize_handles(tiling: Tiling) -> Vec<AnyElement> {
    let (e, k) = (px(EDGE), px(CORNER));
    let mut out = Vec::new();
    if !tiling.top {
        out.push(
            handle(ResizeEdge::Top, CursorStyle::ResizeUpDown)
                .top_0()
                .left(k)
                .right(k)
                .h(e),
        );
    }
    if !tiling.bottom {
        out.push(
            handle(ResizeEdge::Bottom, CursorStyle::ResizeUpDown)
                .bottom_0()
                .left(k)
                .right(k)
                .h(e),
        );
    }
    if !tiling.left {
        out.push(
            handle(ResizeEdge::Left, CursorStyle::ResizeLeftRight)
                .left_0()
                .top(k)
                .bottom(k)
                .w(e),
        );
    }
    if !tiling.right {
        out.push(
            handle(ResizeEdge::Right, CursorStyle::ResizeLeftRight)
                .right_0()
                .top(k)
                .bottom(k)
                .w(e),
        );
    }
    if !tiling.top && !tiling.left {
        out.push(
            handle(ResizeEdge::TopLeft, CursorStyle::ResizeUpLeftDownRight)
                .top_0()
                .left_0()
                .size(k),
        );
    }
    if !tiling.top && !tiling.right {
        out.push(
            handle(ResizeEdge::TopRight, CursorStyle::ResizeUpRightDownLeft)
                .top_0()
                .right_0()
                .size(k),
        );
    }
    if !tiling.bottom && !tiling.left {
        out.push(
            handle(ResizeEdge::BottomLeft, CursorStyle::ResizeUpRightDownLeft)
                .bottom_0()
                .left_0()
                .size(k),
        );
    }
    if !tiling.bottom && !tiling.right {
        out.push(
            handle(ResizeEdge::BottomRight, CursorStyle::ResizeUpLeftDownRight)
                .bottom_0()
                .right_0()
                .size(k),
        );
    }
    out.into_iter().map(IntoElement::into_any_element).collect()
}
