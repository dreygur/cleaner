#[cfg(any(test, feature = "shot"))]
mod demo;
mod engine;
#[cfg(feature = "lens")]
mod lens;
mod root;
mod screens;
mod state;
mod theme;
mod view;
mod widgets;

use gpui::{
    App, AppContext, Bounds, KeyBinding, Menu, MenuItem, QuitMode, TitlebarOptions, WindowBounds,
    WindowOptions, actions, point, px, size,
};

use crate::root::{KEY_CONTEXT, Root};
use crate::theme::{WINDOW_H, WINDOW_W};

actions!(cleaner, [Quit, CloseWindow, OpenSettings, Back]);

/// Same as the macOS bundle id and packaging/linux/com.dreygur.cleaner.desktop.in.
#[cfg(target_os = "linux")]
const APP_ID: &str = "com.dreygur.cleaner";

/// Where the traffic lights sit, centered in the 44px title bar.
const LIGHTS_AT: (f32, f32) = (16., 15.);

/// Quit, close and settings. GPUI resolves "secondary" only when loading a
/// keymap file, so each OS names its own modifier.
#[cfg(target_os = "macos")]
const KEYS: [&str; 3] = ["cmd-q", "cmd-w", "cmd-,"];
#[cfg(target_os = "linux")]
const KEYS: [&str; 3] = ["ctrl-q", "ctrl-w", "ctrl-,"];

fn bind(cx: &mut App) {
    let [quit, close, settings] = KEYS;
    cx.bind_keys([
        KeyBinding::new(quit, Quit, None),
        KeyBinding::new(close, CloseWindow, Some(KEY_CONTEXT)),
        KeyBinding::new(settings, OpenSettings, Some(KEY_CONTEXT)),
        KeyBinding::new("escape", Back, Some(KEY_CONTEXT)),
    ]);
    cx.on_action(|_: &Quit, cx| cx.quit());
    cx.set_menus([Menu::new(view::APP_TITLE).items([MenuItem::action(view::QUIT, Quit)])]);
}

fn window_options(cx: &App) -> WindowOptions {
    let bounds = Bounds::centered(None, size(px(WINDOW_W), px(WINDOW_H)), cx);
    WindowOptions {
        window_bounds: Some(WindowBounds::Windowed(bounds)),
        window_min_size: Some(size(px(WINDOW_W), px(WINDOW_H))),
        titlebar: Some(TitlebarOptions {
            title: Some(view::APP_TITLE.into()),
            appears_transparent: true,
            traffic_light_position: Some(point(px(LIGHTS_AT.0), px(LIGHTS_AT.1))),
        }),
        app_owns_titlebar_drag: true,
        // macOS keeps its traffic lights; Linux compositors would add a
        // second title bar above the app's own.
        #[cfg(target_os = "linux")]
        window_decorations: Some(gpui::WindowDecorations::Client),
        // Matches the desktop entry, so the launcher's icon shows on the window.
        #[cfg(target_os = "linux")]
        app_id: Some(APP_ID.into()),
        ..Default::default()
    }
}

/// Without an accessibility tree on macOS: GPUI crashes on window close on
/// macOS 27.0.1 while VoiceOver is attached. Linux exposes it over AT-SPI.
fn application() -> gpui::Application {
    let platform = gpui_platform::current_platform(false);
    if cfg!(target_os = "macos") {
        return gpui::Application::new_inaccessible(platform);
    }
    gpui::Application::with_platform(platform)
}

fn run() {
    application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(|cx: &mut App| {
            theme::load_fonts(cx);
            bind(cx);
            let opened = cx.open_window(window_options(cx), |window, cx| {
                let root = cx.new(Root::live);
                // Redraw in the other palette when macOS switches appearance.
                root.update(cx, |_, cx| {
                    cx.observe_window_appearance(window, |_, _, cx| cx.notify())
                        .detach()
                });
                #[cfg(feature = "lens")]
                {
                    let lens = lens::start(cx);
                    root.update(cx, |r, _| r.lens = lens);
                }
                let focus = root.read(cx).focus.clone();
                window.focus(&focus, cx);
                root
            });
            if let Err(e) = opened {
                eprintln!("[-] window: {e}");
                cx.quit();
            }
            cx.activate(true);
        });
}

#[cfg(feature = "shot")]
const SHOT_LIGHT: &str = "--light";

/// Renders one demo screen headless and writes a PNG at 2x, dark unless
/// `--light` follows: `cleaner-ui --shot 3-review out.png --light`.
#[cfg(feature = "shot")]
fn shot(name: &str, out: &str, light: bool) -> Result<(), String> {
    use gpui::VisualTestAppContext;

    let app = demo::app_for(name).ok_or_else(|| format!("unknown screen {name}"))?;
    widgets::freeze();
    let mode = if light {
        theme::Mode::Light
    } else {
        theme::Mode::Dark
    };
    let mut cx = VisualTestAppContext::new(gpui_platform::current_platform(false));
    cx.update(|cx| theme::load_fonts(cx));
    let options = cx.update(|cx| window_options(cx));
    let window = cx
        .update(|cx| {
            cx.open_window(options, |_, cx| {
                cx.new(|cx| {
                    let mut root = Root::demo(app, demo::settings(), demo::HOME, demo::NOW, cx);
                    root.theme = mode;
                    root
                })
            })
        })
        .map_err(|e| e.to_string())?;
    cx.update(|cx| {
        cx.update_window(window.into(), |_, window, cx| {
            window.refresh();
            window.draw(cx).clear(cx);
        })
    })
    .map_err(|e| e.to_string())?;
    cx.run_until_parked();
    let img = cx
        .capture_screenshot(window.into())
        .map_err(|e| e.to_string())?;
    img.save(out).map_err(|e| e.to_string())
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    match args.iter().position(|a| a == "--shot") {
        #[cfg(feature = "shot")]
        Some(i)
            if args.len() == i + 3 || (args.len() == i + 4 && args[i + 3] == SHOT_LIGHT) =>
        {
            if let Err(e) = shot(&args[i + 1], &args[i + 2], args.len() == i + 4) {
                eprintln!("[-] shot: {e}");
                std::process::exit(1);
            }
        }
        Some(_) => {
            eprintln!(
                "[-] usage: cleaner-ui --shot NAME OUT [--light] (build with --features shot)"
            );
            std::process::exit(2);
        }
        None => run(),
    }
}
