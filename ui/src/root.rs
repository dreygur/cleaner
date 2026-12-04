//! The window's one view: it owns the state machine, the settings and the
//! engine child, turns clicks into state changes, and polls engine events.

use std::path::{Path, PathBuf};
use std::process::Child;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver, Sender};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cleaner::settings::{CONFIG_PATH, Settings};
use gpui::{
    App, Context, FocusHandle, InteractiveElement, IntoElement, ParentElement, PathPromptOptions,
    Render, Styled, Task, Window, div, px,
};

use crate::engine::{self, Event};
use crate::screens;
use crate::state::{self, Screen, Sort};
use crate::theme::{self, Mode, SANS, c};
use crate::widgets::Act;
use crate::{Back, CloseWindow, OpenSettings};

/// How often engine events are drained into the UI.
const POLL: Duration = Duration::from_millis(16);
pub const KEY_CONTEXT: &str = "Cleaner";
const THEME_FILE: &str = "theme";

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

pub fn home() -> String {
    std::env::home_dir()
        .map(|h| h.to_string_lossy().into_owned())
        .unwrap_or_default()
}

/// One folder, picked in the platform's own dialog.
const FOLDER_PROMPT: PathPromptOptions = PathPromptOptions {
    files: false,
    directories: true,
    multiple: false,
    prompt: None,
};

/// The window app keeps its palette next to the engine config, in a file
/// of its own, so the config the command line shares stays untouched.
fn theme_file(config: &Path) -> PathBuf {
    config.with_file_name(THEME_FILE)
}

fn load_theme(path: &Path) -> Mode {
    std::fs::read_to_string(path)
        .map(|s| Mode::parse(&s))
        .unwrap_or_default()
}

pub struct Root {
    pub app: state::App,
    pub settings: Settings,
    config: Option<PathBuf>,
    home: String,
    /// Fixed clock for demo screens; live roots read the real one.
    clock: Option<u64>,
    tx: Sender<Event>,
    rx: Option<Receiver<Event>>,
    pub child: Option<Child>,
    pub focus: FocusHandle,
    pub theme: Mode,
    _poll: Option<Task<()>>,
    #[cfg(feature = "lens")]
    pub lens: Option<crate::lens::Lens>,
}

impl Root {
    /// The real window: loads settings, starts a scan, polls the engine, and
    /// stops a running scan when the app quits.
    pub fn live(cx: &mut Context<Self>) -> Self {
        let (tx, rx) = mpsc::channel();
        let home = home();
        let config = PathBuf::from(&home).join(CONFIG_PATH);
        let settings = Settings::load(&config).unwrap_or_else(|e| {
            eprintln!("[-] {e}");
            Settings::default()
        });
        let poll = cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(POLL).await;
                let alive = this.update(cx, |root, cx| {
                    if root.drain() {
                        cx.notify();
                    }
                });
                if alive.is_err() {
                    break;
                }
            }
        });
        // A scan has no reason to outlive the window. A deletion keeps going,
        // as the Deleting screen promises.
        cx.on_app_quit(|root, _| {
            root.kill_scan();
            async {}
        })
        .detach();

        let mut root = Self {
            app: state::App::default(),
            settings,
            theme: load_theme(&theme_file(&config)),
            config: Some(config),
            home,
            clock: None,
            tx,
            rx: Some(rx),
            child: None,
            focus: cx.focus_handle(),
            _poll: Some(poll),
            #[cfg(feature = "lens")]
            lens: None,
        };
        root.rescan();
        root
    }

    /// A screen from fixed data. It never starts the engine: with no
    /// receiver and no config, scans, deletes and saves are skipped.
    #[cfg(any(test, feature = "shot"))]
    pub fn demo(
        app: state::App,
        settings: Settings,
        home: &str,
        clock: u64,
        cx: &mut Context<Self>,
    ) -> Self {
        let (tx, _) = mpsc::channel();
        Self {
            app,
            settings,
            config: None,
            home: home.into(),
            clock: Some(clock),
            tx,
            rx: None,
            child: None,
            focus: cx.focus_handle(),
            theme: Mode::Dark,
            _poll: None,
            #[cfg(feature = "lens")]
            lens: None,
        }
    }

    fn now(&self) -> u64 {
        self.clock.unwrap_or_else(now)
    }

    fn drain(&mut self) -> bool {
        let Some(rx) = &self.rx else { return false };
        let mut changed = false;
        while let Ok(event) = rx.try_recv() {
            match event {
                Event::Scan(e) => self.app.on_scan(e),
                Event::Delete(e) => self.app.on_delete(e),
            }
            changed = true;
        }
        changed
    }

    fn kill_scan(&mut self) {
        if self.app.screen == Screen::Scanning
            && let Some(child) = self.child.as_mut()
        {
            let _ = child.kill();
        }
    }

    fn save(&self) {
        let Some(config) = &self.config else { return };
        if let Err(e) = self.settings.save(config) {
            eprintln!("[-] {e}");
        }
    }

    /// Switches the palette and remembers it for the next launch.
    pub fn set_theme(&mut self, mode: Mode) {
        self.theme = mode;
        let Some(config) = &self.config else { return };
        if let Err(e) = std::fs::write(theme_file(config), mode.name()) {
            eprintln!("[-] theme: {e}");
        }
    }

    fn start_delete(&mut self, paths: Vec<String>) {
        if paths.is_empty() || self.rx.is_none() {
            return;
        }
        self.child = engine::delete(&paths, self.tx.clone()).ok();
    }

    pub fn rescan(&mut self) {
        self.app.rescan();
        if self.rx.is_some() {
            self.child = engine::scan(self.tx.clone()).ok();
        }
    }

    pub fn cancel_scan(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
        }
        self.app.cancel_scan();
    }

    pub fn sort(&mut self, untouched: bool) {
        self.app.set_sort(if untouched {
            Sort::Untouched
        } else {
            Sort::Size
        });
    }

    pub fn confirm(&mut self) {
        let paths = self.app.confirm();
        self.start_delete(paths);
    }

    pub fn stop(&mut self) {
        self.app.stop();
        if let Some(child) = &self.child {
            engine::interrupt(child);
        }
    }

    pub fn retry(&mut self) {
        let paths = self.app.retry_failed();
        self.start_delete(paths);
    }

    pub fn show(&mut self, i: usize, cx: &mut Context<Self>) {
        if let Some(p) = self.app.failed().nth(i) {
            cx.reveal_path(Path::new(&p.path));
        }
    }

    /// The root a switch row stands for, in the order `view::settings` lists them.
    fn root_at(&self, i: usize) -> Option<PathBuf> {
        std::iter::once(PathBuf::from(&self.home))
            .chain(self.app.disks.iter().map(PathBuf::from))
            .chain(self.settings.extra_roots.iter().cloned())
            .nth(i)
    }

    pub fn toggle_root(&mut self, i: usize) {
        let Some(root) = self.root_at(i) else { return };
        match self.settings.disabled.iter().position(|d| *d == root) {
            Some(at) => {
                self.settings.disabled.remove(at);
            }
            None => self.settings.disabled.push(root),
        }
        self.save();
    }

    fn add_root(&mut self, dir: PathBuf) {
        if !self.settings.extra_roots.contains(&dir) {
            self.settings.extra_roots.push(dir);
            self.save();
        }
    }

    /// The dialog answers later, so the pick lands in a task.
    pub fn add_folder(&mut self, cx: &mut Context<Self>) {
        if self.config.is_none() {
            return;
        }
        let picked = cx.prompt_for_paths(FOLDER_PROMPT);
        cx.spawn(async move |this, cx| {
            let dir = match picked.await {
                Ok(Ok(Some(paths))) => paths.into_iter().next(),
                Ok(Err(e)) => {
                    eprintln!("[-] folder picker: {e}");
                    None
                }
                _ => None,
            };
            let Some(dir) = dir else { return };
            let _ = this.update(cx, |root, cx| {
                root.add_root(dir);
                cx.notify();
            });
        })
        .detach();
    }

    pub fn remove_keep(&mut self, i: usize) {
        if i < self.settings.keep.len() {
            self.settings.keep.remove(i);
            self.save();
        }
    }

    /// Escape: leaves Settings or the Confirm dialog, else does nothing.
    pub fn back(&mut self) {
        match self.app.screen {
            Screen::Settings => self.app.close_settings(),
            Screen::Confirm => self.app.back_to_review(),
            _ => {}
        }
    }

    fn body(&self, cx: &mut Context<Self>) -> gpui::AnyElement {
        let now = self.now();
        let app = &self.app;
        match app.screen {
            Screen::Scanning => {
                screens::scanning(&crate::view::scanning(app, now), cx).into_any_element()
            }
            Screen::Nothing => screens::nothing(&crate::view::nothing(app), cx).into_any_element(),
            Screen::Review | Screen::Confirm => screens::review(
                &crate::view::review(app, now, app.screen == Screen::Confirm),
                cx,
            )
            .into_any_element(),
            Screen::Deleting => {
                screens::deleting(&crate::view::deleting(app), cx).into_any_element()
            }
            Screen::Done | Screen::Partial => {
                screens::finished(&crate::view::finished(app), cx).into_any_element()
            }
            Screen::Settings => {
                let v = crate::view::settings(&self.home, &app.disks, &self.settings);
                let theme = self.theme;
                screens::settings(&v, theme, cx).into_any_element()
            }
        }
    }
}

/// Wraps a `Root` method as a widget action that re-renders afterwards.
pub fn act(cx: &Context<Root>, f: impl Fn(&mut Root) + 'static) -> Act {
    act_cx(cx, move |root, _| f(root))
}

/// Same as `act`, for methods that reach the platform through the context.
pub fn act_cx(cx: &Context<Root>, f: impl Fn(&mut Root, &mut Context<Root>) + 'static) -> Act {
    let weak = cx.weak_entity();
    Rc::new(move |_: &mut Window, cx: &mut App| {
        let _ = weak.update(cx, |root, cx| {
            f(root, cx);
            cx.notify();
        });
    })
}

impl Render for Root {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        theme::apply(self.theme, window.appearance());
        let screen = self.app.screen;
        let body = self.body(cx);
        let tiling = screens::frame::client(window);
        let controls = tiling.map(|_| screens::frame::controls(window).into_any_element());
        let handles = tiling
            .map(screens::frame::resize_handles)
            .unwrap_or_default();
        div()
            .key_context(KEY_CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(|root, _: &Back, _, cx| {
                root.back();
                cx.notify();
            }))
            .on_action(cx.listener(|root, _: &OpenSettings, _, cx| {
                root.app.open_settings();
                cx.notify();
            }))
            .on_action(|_: &CloseWindow, window, _| window.remove_window())
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(c(theme::CANVAS))
            .text_color(c(theme::TEXT))
            .font_family(SANS)
            .text_size(px(14.))
            .child(screens::title_bar(screen, controls, cx))
            .child(div().flex_1().min_h_0().flex().flex_col().child(body))
            .children(self.dock())
            .children(handles)
    }
}

impl Root {
    #[cfg(feature = "lens")]
    fn dock(&self) -> Option<gpui::Entity<gpui_lens::Dock>> {
        self.lens.as_ref().map(|l| l.dock.clone())
    }

    /// No devtools without the `lens` feature.
    #[cfg(not(feature = "lens"))]
    fn dock(&self) -> Option<gpui::AnyElement> {
        None
    }
}

#[cfg(test)]
mod tests {
    use gpui::{Entity, Modifiers, TestAppContext, VisualTestContext};

    use super::Root;
    use crate::demo;
    use crate::state::{Check, Screen, Sort};
    use crate::theme::Mode;

    const SCREENS: [&str; 8] = [
        "1-scanning",
        "2-nothing-to-clean",
        "3-review",
        "4-confirm",
        "5-deleting",
        "6-done",
        "7-partial-failure",
        "8-settings",
    ];

    fn open<'a>(
        name: &str,
        cx: &'a mut TestAppContext,
    ) -> (Entity<Root>, &'a mut VisualTestContext) {
        let app = demo::app_for(name).unwrap();
        cx.update(crate::bind);
        let (root, cx) = cx
            .add_window_view(|_, cx| Root::demo(app, demo::settings(), demo::HOME, demo::NOW, cx));
        cx.update(|window, cx| {
            let focus = root.read(cx).focus.clone();
            window.focus(&focus, cx);
        });
        cx.run_until_parked();
        (root, cx)
    }

    fn click(cx: &mut VisualTestContext, selector: &'static str) {
        let bounds = cx
            .debug_bounds(selector)
            .unwrap_or_else(|| panic!("no element {selector}"));
        cx.simulate_mouse_move(bounds.center(), None, Modifiers::default());
        cx.simulate_click(bounds.center(), Modifiers::default());
        cx.run_until_parked();
    }

    fn screen(root: &Entity<Root>, cx: &mut VisualTestContext) -> Screen {
        root.read_with(cx, |r, _| r.app.screen)
    }

    #[gpui::test]
    fn every_screen_renders(cx: &mut TestAppContext) {
        for name in SCREENS {
            let expected = demo::app_for(name).unwrap().screen;
            let (root, cx) = open(name, cx);
            assert_eq!(screen(&root, cx), expected, "{name}");
        }
    }

    #[gpui::test]
    fn group_checkbox_selects_the_group(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        assert_eq!(
            root.read_with(cx, |r, _| r.app.groups[2].check()),
            Check::None
        );
        click(cx, "group-check-2");
        assert_eq!(
            root.read_with(cx, |r, _| r.app.groups[2].check()),
            Check::All
        );
    }

    #[gpui::test]
    fn clicking_a_group_opens_it(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        assert!(!root.read_with(cx, |r, _| r.app.groups[1].open));
        click(cx, "group-1");
        assert!(root.read_with(cx, |r, _| r.app.groups[1].open));
    }

    #[gpui::test]
    fn sort_switch_orders_by_age(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        click(cx, "sort-untouched");
        assert_eq!(root.read_with(cx, |r, _| r.app.sort), Sort::Untouched);
    }

    #[gpui::test]
    fn select_safe_leaves_friction_groups_out(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        click(cx, "clear");
        click(cx, "select-safe");
        root.read_with(cx, |r, _| {
            for g in &r.app.groups {
                assert_eq!(g.check() == Check::All, !g.friction(), "{}", g.report.id);
            }
        });
    }

    #[gpui::test]
    fn delete_asks_and_back_returns(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        click(cx, "delete");
        assert_eq!(screen(&root, cx), Screen::Confirm);
        click(cx, "confirm-back");
        assert_eq!(screen(&root, cx), Screen::Review);
    }

    #[gpui::test]
    fn confirming_a_demo_starts_no_engine(cx: &mut TestAppContext) {
        let (root, cx) = open("4-confirm", cx);
        click(cx, "confirm-delete");
        assert_eq!(screen(&root, cx), Screen::Deleting);
        assert!(root.read_with(cx, |r, _| r.child.is_none()));
    }

    #[gpui::test]
    fn scan_again_from_review_starts_a_scan(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        click(cx, "scan-again");
        assert_eq!(screen(&root, cx), Screen::Scanning);
        root.read_with(cx, |r, _| {
            assert!(r.app.groups.is_empty());
            assert!(r.child.is_none(), "a demo starts no engine");
        });
    }

    #[gpui::test]
    fn settings_icon_opens_settings(cx: &mut TestAppContext) {
        let (root, cx) = open("3-review", cx);
        click(cx, "settings");
        assert_eq!(screen(&root, cx), Screen::Settings);
        click(cx, "back");
        assert_eq!(screen(&root, cx), Screen::Review);
    }

    #[gpui::test]
    fn theme_switch_picks_the_palette(cx: &mut TestAppContext) {
        let (root, cx) = open("8-settings", cx);
        click(cx, "theme-light");
        assert_eq!(root.read_with(cx, |r, _| r.theme), Mode::Light);
        click(cx, "theme-system");
        assert_eq!(root.read_with(cx, |r, _| r.theme), Mode::System);
    }

    #[test]
    fn a_saved_theme_loads_back() {
        let dir = std::env::temp_dir().join(format!("cleaner-theme-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let file = super::theme_file(&dir.join("config.toml"));
        assert_eq!(
            super::load_theme(&file),
            Mode::System,
            "no file means System"
        );
        std::fs::write(&file, Mode::Dark.name()).unwrap();
        assert_eq!(super::load_theme(&file), Mode::Dark);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[gpui::test]
    fn escape_closes_settings(cx: &mut TestAppContext) {
        let (root, cx) = open("8-settings", cx);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_ne!(screen(&root, cx), Screen::Settings);
    }

    #[gpui::test]
    fn escape_closes_confirm(cx: &mut TestAppContext) {
        let (root, cx) = open("4-confirm", cx);
        cx.simulate_keystrokes("escape");
        cx.run_until_parked();
        assert_eq!(screen(&root, cx), Screen::Review);
    }
}
