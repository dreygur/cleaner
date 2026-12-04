//! Turns the state machine into one plain struct per screen. Every string
//! the user reads is built here, so the screens only lay things out.

use cleaner::report::{FailReason, RuleKind};
use cleaner::settings::Settings;
use cleaner::util::human_size;

use crate::state::{App, Check, Group, Outcome, Planned, Sort};
use crate::theme::Mode;

const DAY: u64 = 86_400;
/// Projects untouched this long are called out.
const OLD_AFTER_DAYS: u64 = 90;

// Fixed copy, carried over word for word from the Slint screens.
pub const APP_TITLE: &str = "Cleaner";
pub const SETTINGS: &str = "Settings";
pub const BACK_TO_RESULTS: &str = "Back to results";
pub const FREE_NOW: &str = "FREE NOW";
pub const FREE_BEFORE: &str = "FREE BEFORE";
pub const AFTER_SELECTION: &str = "AFTER SELECTION";
pub const SCANNING: &str = "SCANNING";
pub const FOUND_SO_FAR: &str = "found so far";
pub const SEARCHING: &str = "SEARCHING";
pub const GROUPS_FOUND: &str = "Groups found, largest first";
pub const SCAN_TAKES: &str = "Usually takes 1 to 10 seconds.";
pub const CANCEL: &str = "Cancel";
pub const NOTHING_TITLE: &str = "Nothing to clean";
pub const NOTHING_LEAD: &str = "No build folders or caches matched in the places Cleaner looks.";
pub const NOTHING_DISK: &str = "Your disk has ";
pub const NOTHING_TAIL: &str = " free.";
pub const SEARCHED: &str = "SEARCHED";
pub const SKIPPED: &str = "SKIPPED BY DESIGN";
#[cfg(target_os = "macos")]
pub const SKIPPED_TEXT: &str = "~/Library, media folders, hidden folders directly under a root, every .git, and network or read-only disks.";
#[cfg(target_os = "linux")]
pub const SKIPPED_TEXT: &str = "~/snap, media folders, hidden folders directly under a root, every .git, and network or read-only disks.";
pub const RESCAN: &str = "Rescan";
pub const CHANGE_FOLDERS: &str = "Change search folders";
pub const SCAN_COMPLETE: &str = "SCAN COMPLETE";
pub const CAN_BE_CLEARED: &str = "can be cleared";
pub const REVIEW_LEDE: &str =
    "Build output and caches that a tool can rebuild or download again. Nothing is selected yet.";
pub const BY_SIZE: &str = "Largest first. Open a group to pick single folders.";
pub const BY_AGE: &str = "Least recently touched first. Open a group to pick single folders.";
pub const SORT_SIZE: &str = "Size";
pub const SORT_UNTOUCHED: &str = "Untouched";
pub const SELECT_SAFE: &str = "Select all safe groups";
pub const CLEAR: &str = "Clear selection";
pub const REBUILDS_WITH: &str = "Rebuilds with";
pub const CONFIRM_NOTE: &str = "Each path is checked again just before it is deleted. Anything that fails the check is skipped.";
pub const BACK: &str = "Back";
pub const DELETING: &str = "DELETING · PERMANENT";
pub const DELETING_LEDE: &str =
    "Closing the window does not stop this. Use Stop to finish the current group and halt.";
pub const BY_GROUP: &str = "Progress by group";
pub const DELETE_NOTE: &str = "Each folder is checked again just before it is removed.";
pub const STOP: &str = "Stop after current group";
pub const STOPPING: &str = "Stopping after this group…";
pub const NOW_REMOVING: &str = " · now removing ";
pub const DONE: &str = "DONE";
pub const SCAN_AGAIN: &str = "Scan again";
pub const QUIT: &str = "Quit";
pub const WITH_ERRORS: &str = "FINISHED WITH ERRORS";
pub const NOT_DELETED: &str = "Not deleted · ";
#[cfg(target_os = "macos")]
pub const SHOW_IN_FINDER: &str = "Show in Finder";
#[cfg(target_os = "linux")]
pub const SHOW_IN_FINDER: &str = "Show in folder";
pub const RETRY_NOTE: &str = "Fix the cause, then retry only the folders that failed.";
pub const WHERE_TITLE: &str = "Where Cleaner looks";
pub const WHERE_LEAD: &str = "Changes apply on the next scan. They are saved to ";
pub const CONFIG_FILE: &str = "~/.config/cleaner/config.toml";
pub const WHERE_TAIL: &str = ", the same file the command line reads.";
pub const SEARCH_FOLDERS: &str = "SEARCH FOLDERS";
#[cfg(target_os = "macos")]
pub const NEVER_SEARCHED: &str =
    "Network shares, read-only disk images and Time Machine disks are never searched.";
#[cfg(target_os = "linux")]
pub const NEVER_SEARCHED: &str =
    "Network shares, read-only disks and backup disks are never searched.";
pub const ADD_FOLDER: &str = "Add folder…";
pub const ALWAYS_KEEP: &str = "Always keep";
pub const NEVER_OFFERED: &str = "Never offered for deletion";
pub const REMOVE: &str = "Remove";
pub const APPEARANCE: &str = "APPEARANCE";
#[cfg(target_os = "macos")]
pub const APPEARANCE_NOTE: &str = "Applies at once. System follows the macOS appearance.";
#[cfg(target_os = "linux")]
pub const APPEARANCE_NOTE: &str = "Applies at once. System follows the desktop appearance.";
#[cfg(target_os = "macos")]
pub const LOCKED: &str = "Built in and locked: Documents, Desktop, Downloads, Pictures, Movies, Music, Library, Applications and Public are always refused, as are symlinks and disk roots.";
#[cfg(target_os = "linux")]
pub const LOCKED: &str = "Built in and locked: Documents, Desktop, Downloads, Pictures, Videos, Music, Templates, Public and snap are always refused, as are symlinks and disk roots.";

#[derive(Clone, Debug, PartialEq)]
pub struct TargetRow {
    pub path: String,
    pub age: String,
    pub old: bool,
    pub size: String,
    pub checked: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GroupRow {
    pub name: String,
    pub slug: String,
    pub regen: String,
    pub command: bool,
    pub tail: String,
    pub tag: String,
    pub size: String,
    /// Share of the largest group, 0 to 1.
    pub bar: f32,
    /// Selected share of the largest group, 0 to 1.
    pub bar_sel: f32,
    pub check: Check,
    pub open: bool,
    pub targets: Vec<TargetRow>,
}

/// A search folder: on the scanning screens `done` tells whether it is
/// searched yet, in Settings `on` tells whether it is searched at all.
#[derive(Clone, Debug, PartialEq)]
pub struct FolderRow {
    pub path: String,
    pub note: String,
    pub on: bool,
    pub done: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct LineRow {
    pub name: String,
    pub slug: String,
    pub note: String,
    pub regen: String,
    pub command: bool,
    pub size: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    Waiting,
    Working,
    Done,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ProgressRow {
    pub name: String,
    pub slug: String,
    pub state: Progress,
    pub note: String,
    pub current: String,
    pub size: String,
    pub progress: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct FailRow {
    pub path: String,
    pub reason: String,
    pub detail: String,
    pub size: String,
}

/// A run of hint text; `code` runs are shown as commands.
#[derive(Clone, Debug, PartialEq)]
pub struct Seg {
    pub text: String,
    pub code: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ScanningView {
    pub found: String,
    pub lede: String,
    pub free: String,
    pub progress: f32,
    pub roots: Vec<FolderRow>,
    pub groups: Vec<GroupRow>,
    pub measured: String,
    pub skeletons: usize,
}

#[derive(Clone, Debug, PartialEq)]
pub struct NothingView {
    pub free: String,
    pub roots: Vec<FolderRow>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ConfirmView {
    pub title: String,
    pub body: String,
    pub rows: Vec<LineRow>,
    pub delete_label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct ReviewView {
    pub eyebrow: String,
    pub total: String,
    pub free: String,
    pub after: String,
    pub groups: Vec<GroupRow>,
    pub untouched: bool,
    pub folders: String,
    pub groups_text: String,
    pub delete_label: String,
    pub can_delete: bool,
    /// Set while the Confirm dialog is open over the review.
    pub confirm: Option<ConfirmView>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeletingView {
    pub freed: String,
    pub of: String,
    pub free: String,
    pub progress: f32,
    pub rows: Vec<ProgressRow>,
    pub meta: String,
    pub stopping: bool,
}

/// Done when `failures` is empty, Partial otherwise.
#[derive(Clone, Debug, PartialEq)]
pub struct FinishedView {
    pub freed: String,
    pub from: String,
    pub lede: String,
    pub before: String,
    pub now: String,
    pub rows: Vec<LineRow>,
    pub hint: Vec<Seg>,
    pub failures: Vec<FailRow>,
    pub deleted_title: String,
    pub retry_label: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SettingsView {
    pub roots: Vec<FolderRow>,
    pub keep: Vec<String>,
}

fn plural(n: usize, one: &str) -> String {
    if n == 1 {
        format!("1 {one}")
    } else {
        format!("{n} {one}s")
    }
}

/// `~/...` under home, absolute elsewhere.
pub fn display_path(home: &str, path: &str) -> String {
    if path == home {
        return "~/".into();
    }
    match path.strip_prefix(home).and_then(|r| r.strip_prefix('/')) {
        Some(rel) if !home.is_empty() => format!("~/{rel}"),
        _ => path.into(),
    }
}

/// "untouched 8 months" once a project has sat for 90 days, else how
/// recently it changed. The bool says whether it counts as old.
pub fn age(modified: Option<u64>, now: u64) -> (String, bool) {
    let Some(m) = modified else {
        return (String::new(), false);
    };
    let days = now.saturating_sub(m) / DAY;
    if days >= OLD_AFTER_DAYS {
        return (format!("untouched {} months", days / 30), true);
    }
    let text = match days {
        0 => "modified today".to_string(),
        1..=13 => format!("modified {} ago", plural(days as usize, "day")),
        14..=59 => format!("modified {} ago", plural((days / 7) as usize, "week")),
        _ => format!("modified {} ago", plural((days / 30) as usize, "month")),
    };
    (text, false)
}

/// "2.9 of 9.8 GiB": the unit is written once when both sides share it.
fn part_of(part: u64, whole: u64) -> String {
    let (a, b) = (human_size(part), human_size(whole));
    match (a.rsplit_once(' '), b.rsplit_once(' ')) {
        (Some((na, ua)), Some((_, ub))) if ua == ub => format!("{na} of {b}"),
        _ => format!("{a} of {b}"),
    }
}

fn reason(r: FailReason) -> (&'static str, &'static str) {
    match r {
        FailReason::PermissionDenied => (
            "Permission denied",
            "Cleaner has no write access to this folder.",
        ),
        FailReason::SymlinkRejected => (
            "Symlink rejected",
            "Cleaner never deletes through a symlink.",
        ),
        FailReason::Gone => (
            "Path gone",
            "It was moved or removed before Cleaner got to it.",
        ),
        FailReason::Protected => ("Protected", "This location is always refused."),
        FailReason::NotAllowed => (
            "Not allowed",
            "No rule offers this path any more, or it is kept.",
        ),
        FailReason::Other => ("Failed", ""),
    }
}

fn friction_tag(id: &str) -> &'static str {
    match id {
        "cargo-registry" | "docker-images" | "podman-images" => {
            "Needs network to restore · not in Select all"
        }
        "trash" | "docker-volumes" | "podman-volumes" => "Cannot be restored · not in Select all",
        _ => "",
    }
}

fn group_row(app: &App, g: &Group, max: u64, now: u64, selectable: bool) -> GroupRow {
    let r = &g.report;
    let frac = |n: u64| if max == 0 { 0.0 } else { n as f32 / max as f32 };
    let tail = match r.kind {
        RuleKind::Artifact if selectable => format!(" · {}", plural(r.targets.len(), "folder")),
        _ => String::new(),
    };
    let targets = r
        .targets
        .iter()
        .zip(&g.selected)
        .map(|(t, on)| {
            let (age, old) = age(t.modified, now);
            TargetRow {
                path: display_path(&app.home, &t.path),
                age,
                old,
                size: human_size(t.size),
                checked: *on,
            }
        })
        .collect();
    GroupRow {
        name: r.description.clone(),
        slug: r.id.clone(),
        regen: r.regen.clone(),
        command: r.regen_is_command,
        tail,
        tag: friction_tag(&r.id).into(),
        size: human_size(r.size),
        bar: frac(r.size),
        bar_sel: frac(g.selected_size()),
        check: g.check(),
        open: g.open,
        targets,
    }
}

fn group_rows(app: &App, now: u64, selectable: bool) -> Vec<GroupRow> {
    let max = app.groups.iter().map(|g| g.report.size).max().unwrap_or(0);
    app.groups
        .iter()
        .map(|g| group_row(app, g, max, now, selectable))
        .collect()
}

fn group_name<'a>(app: &'a App, id: &'a str) -> (&'a str, bool, &'a str) {
    app.groups
        .iter()
        .find(|g| g.report.id == id)
        .map(|g| {
            (
                g.report.description.as_str(),
                g.report.regen_is_command,
                g.report.regen.as_str(),
            )
        })
        .unwrap_or((id, false, ""))
}

/// Planned paths grouped by rule, in plan order.
fn by_rule(plan: &[Planned]) -> Vec<(&str, Vec<&Planned>)> {
    let mut out: Vec<(&str, Vec<&Planned>)> = Vec::new();
    for p in plan {
        match out.iter_mut().find(|(r, _)| *r == p.rule) {
            Some((_, v)) => v.push(p),
            None => out.push((&p.rule, vec![p])),
        }
    }
    out
}

fn freed_of(ps: &[&Planned]) -> u64 {
    ps.iter()
        .map(|p| {
            if let Outcome::Removed(n) = p.outcome {
                n
            } else {
                0
            }
        })
        .sum()
}

fn roots_rows(app: &App) -> Vec<FolderRow> {
    app.roots
        .iter()
        .map(|r| FolderRow {
            path: display_path(&app.home, r),
            note: String::new(),
            on: true,
            done: app.roots_done.contains(r),
        })
        .collect()
}

fn command_hint(app: &App) -> Vec<Seg> {
    let mut cmds: Vec<&str> = Vec::new();
    for (rule, _) in by_rule(&app.plan) {
        let (_, is_cmd, regen) = group_name(app, rule);
        if is_cmd && !cmds.contains(&regen) {
            cmds.push(regen);
        }
    }
    if cmds.is_empty() {
        return Vec::new();
    }
    let text = |t: &str| Seg {
        text: t.into(),
        code: false,
    };
    let mut segs = vec![text("Need them back? Run ")];
    for (i, c) in cmds.iter().enumerate() {
        if i > 0 {
            segs.push(text(if i == cmds.len() - 1 { " or " } else { ", " }));
        }
        segs.push(Seg {
            text: (*c).into(),
            code: true,
        });
    }
    segs.push(text(" in the project."));
    segs
}

fn done_rows(app: &App, with_counts: bool) -> Vec<LineRow> {
    by_rule(&app.plan)
        .into_iter()
        .filter(|(_, ps)| ps.iter().any(|p| matches!(p.outcome, Outcome::Removed(_))))
        .map(|(rule, ps)| {
            let removed = ps
                .iter()
                .filter(|p| matches!(p.outcome, Outcome::Removed(_)))
                .count();
            LineRow {
                name: group_name(app, rule).0.into(),
                slug: rule.into(),
                note: if with_counts {
                    format!("{removed} of {}", plural(ps.len(), "folder"))
                } else {
                    String::new()
                },
                regen: String::new(),
                command: false,
                size: human_size(freed_of(&ps)),
            }
        })
        .collect()
}

fn confirm_rows(app: &App) -> Vec<LineRow> {
    app.groups
        .iter()
        .filter(|g| g.check() != Check::None)
        .map(|g| {
            let n = plural(g.selected.iter().filter(|x| **x).count(), "folder");
            let r = &g.report;
            LineRow {
                name: r.description.clone(),
                slug: r.id.clone(),
                note: format!("{n} · rebuild with"),
                regen: if r.regen_is_command {
                    r.regen.clone()
                } else {
                    format!("{n} · {}", r.regen)
                },
                command: r.regen_is_command,
                size: human_size(g.selected_size()),
            }
        })
        .collect()
}

pub fn scanning(app: &App, now: u64) -> ScanningView {
    let left = app.rules_total.saturating_sub(app.rules_measured);
    ScanningView {
        found: human_size(app.total_size()),
        lede: "Groups appear as soon as they are measured. Nothing is deleted during a scan."
            .into(),
        free: human_size(app.free),
        progress: if app.rules_total == 0 {
            0.0
        } else {
            app.rules_measured as f32 / app.rules_total as f32
        },
        roots: roots_rows(app),
        groups: group_rows(app, now, false),
        measured: format!(
            "{} of {} rules measured",
            app.rules_measured, app.rules_total
        ),
        skeletons: left.min(2),
    }
}

pub fn nothing(app: &App) -> NothingView {
    NothingView {
        free: human_size(app.free),
        roots: roots_rows(app),
    }
}

/// Review, with the Confirm dialog's text when `confirming`.
pub fn review(app: &App, now: u64, confirming: bool) -> ReviewView {
    let selected = human_size(app.selected_size());
    let secs = app.elapsed_ms as f64 / 1000.0;
    let confirm = confirming.then(|| ConfirmView {
        title: format!("Delete {selected} for good?"),
        body: format!(
            "{} will be removed right now. They do not go to the Trash, and Cleaner cannot bring them back.",
            plural(app.selected_folders(), "folder")
        ),
        rows: confirm_rows(app),
        delete_label: format!("Delete {selected}"),
    });
    ReviewView {
        eyebrow: format!(
            "{} · {} · {secs:.1} s",
            plural(app.groups.len(), "group"),
            plural(app.roots.len(), "disk")
        )
        .to_uppercase(),
        total: human_size(app.total_size()),
        free: human_size(app.free),
        after: human_size(app.after_selection()),
        groups: group_rows(app, now, true),
        untouched: app.sort == Sort::Untouched,
        folders: plural(app.selected_folders(), "folder"),
        groups_text: format!("in {} selected", plural(app.selected_groups(), "group")),
        delete_label: format!("Delete {selected}…"),
        can_delete: app.selected_folders() > 0,
        confirm,
    }
}

pub fn deleting(app: &App) -> DeletingView {
    let freed = app.freed();
    let planned = app.planned_size();
    let rows: Vec<ProgressRow> = by_rule(&app.plan)
        .into_iter()
        .map(|(rule, ps)| {
            let finished = ps
                .iter()
                .filter(|p| matches!(p.outcome, Outcome::Removed(_) | Outcome::Failed(..)))
                .count();
            let removing = ps.iter().find(|p| p.outcome == Outcome::Removing);
            let total: u64 = ps.iter().map(|p| p.size).sum();
            let got = freed_of(&ps);
            let state = if finished == ps.len() {
                Progress::Done
            } else if finished > 0 || removing.is_some() {
                Progress::Working
            } else {
                Progress::Waiting
            };
            ProgressRow {
                name: group_name(app, rule).0.into(),
                slug: rule.into(),
                state,
                note: format!("{finished} of {} removed", plural(ps.len(), "folder")),
                current: removing
                    .map(|p| display_path(&app.home, &p.path))
                    .unwrap_or_default(),
                size: match state {
                    Progress::Done => human_size(got),
                    Progress::Working => part_of(got, total),
                    Progress::Waiting => human_size(total),
                },
                progress: if total == 0 {
                    0.0
                } else {
                    got as f32 / total as f32
                },
            }
        })
        .collect();
    DeletingView {
        freed: human_size(freed),
        of: format!("freed of {}", human_size(planned)),
        // Live estimate while deleting; the engine reads the real figure at the end.
        free: human_size(app.free_before + freed),
        progress: if planned == 0 {
            0.0
        } else {
            freed as f32 / planned as f32
        },
        meta: format!(
            "{} · {}",
            plural(rows.len(), "group"),
            plural(app.plan.len(), "folder")
        ),
        rows,
        stopping: app.stopping,
    }
}

pub fn finished(app: &App) -> FinishedView {
    let removed = app.removed().count();
    let failed: Vec<&Planned> = app.failed().collect();
    let mut v = FinishedView {
        freed: human_size(app.freed()),
        from: format!("freed from {}", plural(removed, "folder")),
        lede: String::new(),
        before: human_size(app.free_before),
        now: human_size(app.free),
        rows: done_rows(app, false),
        hint: command_hint(app),
        failures: Vec::new(),
        deleted_title: String::new(),
        retry_label: String::new(),
    };
    if failed.is_empty() {
        return v;
    }
    v.from = format!(
        "freed from {removed} of {}",
        plural(app.plan.len(), "folder")
    );
    v.lede = format!(
        "The rest was deleted. {} could not be removed and {} still on disk.",
        plural(failed.len(), "folder"),
        if failed.len() == 1 { "is" } else { "are" }
    );
    v.failures = failed
        .iter()
        .map(|p| {
            let Outcome::Failed(r, msg) = &p.outcome else {
                unreachable!()
            };
            let (tag, detail) = reason(*r);
            FailRow {
                path: display_path(&app.home, &p.path),
                reason: tag.into(),
                detail: if detail.is_empty() {
                    msg.clone()
                } else {
                    detail.into()
                },
                size: human_size(p.size),
            }
        })
        .collect();
    v.rows = done_rows(app, true);
    v.deleted_title = format!("Deleted · {}", plural(removed, "folder"));
    v.retry_label = format!("Retry {} failed", failed.len());
    v
}

/// Search folder switches: the defaults the engine would use plus added
/// folders, each on unless the config switched it off.
pub fn settings(home: &str, disks: &[String], settings: &Settings) -> SettingsView {
    let row = |path: &str, note: &str| FolderRow {
        path: display_path(home, path),
        note: note.into(),
        on: !settings
            .disabled
            .iter()
            .any(|d| d.to_string_lossy() == path),
        done: false,
    };
    let mut roots = vec![row(home, "Home folder")];
    roots.extend(
        disks
            .iter()
            .map(|d| row(d, "Attached local disk · writable")),
    );
    roots.extend(
        settings
            .extra_roots
            .iter()
            .map(|p| row(&p.to_string_lossy(), "Added folder")),
    );
    let keep = settings
        .keep
        .iter()
        .map(|k| display_path(home, &k.to_string_lossy()))
        .collect();
    SettingsView { roots, keep }
}

/// The word shown for a palette choice in Settings.
pub fn theme_label(mode: Mode) -> &'static str {
    match mode {
        Mode::System => "System",
        Mode::Light => "Light",
        Mode::Dark => "Dark",
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::demo;

    fn app(name: &str) -> App {
        demo::app_for(name).unwrap()
    }

    #[test]
    fn paths_under_home_get_a_tilde() {
        assert_eq!(
            display_path("/Users/me", "/Users/me/Code/riku/target"),
            "~/Code/riku/target"
        );
        assert_eq!(display_path("/Users/me", "/Users/me"), "~/");
        assert_eq!(display_path("/Users/me", "/Users/meow/x"), "/Users/meow/x");
        assert_eq!(
            display_path("/Users/me", "/Volumes/T7/proj/target"),
            "/Volumes/T7/proj/target"
        );
    }

    #[test]
    fn ages_read_like_the_design() {
        let now = 1_000 * DAY;
        assert_eq!(
            age(Some(now - 240 * DAY), now),
            ("untouched 8 months".into(), true)
        );
        assert_eq!(
            age(Some(now - 2 * DAY), now),
            ("modified 2 days ago".into(), false)
        );
        assert_eq!(
            age(Some(now - 21 * DAY), now),
            ("modified 3 weeks ago".into(), false)
        );
        assert_eq!(age(None, now), (String::new(), false));
    }

    #[test]
    fn part_of_writes_a_shared_unit_once() {
        let gib = 1u64 << 30;
        assert_eq!(part_of(gib * 29 / 10, gib * 98 / 10), "2.9 of 9.8 GiB");
        assert_eq!(part_of(512, gib), "512 B of 1.0 GiB");
    }

    #[test]
    fn scanning_counts_measured_rules() {
        let v = scanning(&app("1-scanning"), demo::NOW);
        assert!(v.measured.ends_with("rules measured"));
        assert!(v.skeletons <= 2);
        assert!(!v.groups.is_empty());
    }

    #[test]
    fn nothing_lists_searched_folders() {
        assert!(!nothing(&app("2-nothing-to-clean")).roots.is_empty());
    }

    #[test]
    fn review_has_no_dialog_until_confirming() {
        let a = app("3-review");
        assert!(review(&a, demo::NOW, false).confirm.is_none());
        let v = review(&app("4-confirm"), demo::NOW, true);
        let c = v.confirm.unwrap();
        assert!(c.title.ends_with("for good?"));
        assert!(c.body.contains("do not go to the Trash"));
        assert!(!c.rows.is_empty());
    }

    #[test]
    fn deleting_reports_each_group() {
        let v = deleting(&app("5-deleting"));
        assert!(v.of.starts_with("freed of "));
        assert!(v.rows.iter().any(|r| r.state != Progress::Waiting));
    }

    #[test]
    fn done_has_no_failures_and_partial_does() {
        let done = finished(&app("6-done"));
        assert!(done.failures.is_empty());
        assert!(done.from.starts_with("freed from "));
        let partial = finished(&app("7-partial-failure"));
        assert!(!partial.failures.is_empty());
        assert!(partial.retry_label.starts_with("Retry "));
        assert!(partial.deleted_title.starts_with("Deleted · "));
    }

    #[test]
    fn settings_lists_home_first() {
        let v = settings(demo::HOME, &[demo::DISK.to_string()], &demo::settings());
        assert_eq!(v.roots[0].path, "~/");
        assert_eq!(v.roots[0].note, "Home folder");
        assert_eq!(v.roots[1].note, "Attached local disk · writable");
    }
}
