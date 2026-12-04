use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

use rayon::prelude::*;

use crate::error::{CleanError, Result};
use crate::{container, remove, temp};
use crate::types::{Group, Kind, Rule, Target};
use crate::util::clean_path;
use crate::walker::GIT_DIR;

/// Directories directly under home that hold user data and must never be
/// deleted, even if a rule somehow names one.
#[cfg(target_os = "macos")]
const PROTECTED_NAMES: &[&str] = &[
    "Documents", "Desktop", "Downloads", "Pictures", "Movies", "Music",
    "Library", "Applications", "Public",
];
#[cfg(target_os = "linux")]
const PROTECTED_NAMES: &[&str] = &[
    "Documents", "Desktop", "Downloads", "Pictures", "Videos", "Music",
    "Templates", "Public", "snap",
];

/// Everywhere deletion may happen: the home directory, under its own guards,
/// the mount points of attached disks, and the system temp directories.
#[derive(Clone, Debug)]
pub struct Scope {
    pub home: PathBuf,
    pub volumes: Vec<PathBuf>,
    pub temp: Vec<PathBuf>,
}

/// Path relative to base, or None when path is base itself or lies outside
/// it. strip_prefix compares whole components, so /Users/meow is not under
/// /Users/me.
fn within<'p>(base: &Path, path: &'p Path) -> Option<&'p Path> {
    let rel = path.strip_prefix(clean_path(base)).ok()?;
    if rel.as_os_str().is_empty() {
        return None;
    }
    Some(rel)
}

fn on_volume(volumes: &[PathBuf], path: &Path) -> bool {
    volumes.iter().any(|v| within(v, path).is_some())
}

fn validate(scope: &Scope, path: &Path) -> Result<()> {
    if !path.is_absolute() {
        return Err(CleanError::OutsideHome(path.to_path_buf()));
    }
    let clean = clean_path(path);
    if clean == clean_path(&scope.home) {
        return Err(CleanError::Protected(clean));
    }
    let rel = within(&scope.home, &clean);
    let is_temp = scope.temp.iter().any(|t| clean_path(t) == clean);
    if rel.is_none() && !is_temp && !on_volume(&scope.volumes, &clean) {
        return Err(CleanError::OutsideHome(clean));
    }
    if rel.is_some_and(|r| PROTECTED_NAMES.iter().any(|n| r == Path::new(n))) {
        return Err(CleanError::Protected(clean));
    }

    let meta = fs::symlink_metadata(&clean).map_err(|source| CleanError::Stat {
        path: clean.clone(),
        source,
    })?;
    if meta.file_type().is_symlink() {
        return Err(CleanError::Symlink(clean));
    }
    if !meta.is_dir() {
        return Err(CleanError::NotDirectory(clean));
    }
    Ok(())
}

fn is_artifact(rules: &[Rule], dir: &Path) -> bool {
    let (Some(name), Some(parent)) = (dir.file_name(), dir.parent()) else {
        return false;
    };
    rules.iter().any(|r| {
        r.kind == Kind::Artifact && r.dir == name && (r.marker.is_empty() || parent.join(r.marker).exists())
    })
}

fn device(path: &Path) -> Option<u64> {
    fs::symlink_metadata(path).ok().map(|m| m.dev())
}

/// Whether the scan's walk from root would have reached path, by the same
/// rules the walker follows: it skips every .git and hidden folders right
/// under a root, stops at the first match, and never crosses into another
/// filesystem.
fn walk_reaches(rules: &[Rule], root: &Path, path: &Path) -> bool {
    let root = clean_path(root);
    let Some(rel) = within(&root, path) else {
        return false;
    };
    let parts: Vec<&std::ffi::OsStr> = rel.iter().collect();
    if parts.iter().any(|p| *p == GIT_DIR) {
        return false;
    }
    if parts.len() > 1 && parts[0].as_encoded_bytes().starts_with(b".") {
        return false;
    }
    let mut dir = root.clone();
    for part in &parts[..parts.len() - 1] {
        dir.push(part);
        if is_artifact(rules, &dir) {
            return false;
        }
    }
    let dev = fs::metadata(&root).ok().map(|m| m.dev());
    dev.is_some() && device(path) == dev && path.parent().and_then(device) == dev
}

/// The rule that would have matched path during a scan, or None. A path
/// list handed to `--delete` comes from outside, so each entry must be
/// something a scan could have offered: a fixed cache path, or a rule's
/// directory with its marker beside it that the walk from one of the
/// rule's roots would reach. The keep list is refused here too.
pub fn resolve<'r>(rules: &'r [Rule], keep: &[PathBuf], path: &Path) -> Option<&'r Rule> {
    let path = clean_path(path);
    if keep.iter().any(|k| clean_path(k) == path) {
        return None;
    }
    let name = path.file_name()?.to_str()?;
    let parent = path.parent()?;

    rules.iter().find(|r| match r.kind {
        Kind::Fixed | Kind::Temp | Kind::Prune => r.paths.iter().any(|p| clean_path(p) == path),
        Kind::Artifact => {
            r.dir == name
                && (r.marker.is_empty() || parent.join(r.marker).exists())
                && r.roots.iter().any(|root| walk_reaches(rules, root, &path))
                && !r.prune.iter().any(|p| path.starts_with(clean_path(p)))
        }
    })
}

/// Validates target again and removes it. A Prune target is an engine
/// binary that resolve already matched to the rule, so it runs the rule's
/// commands instead of passing the directory checks.
pub fn remove_target(scope: &Scope, rule: &Rule, target: &Target) -> Result<()> {
    if rule.kind != Kind::Prune {
        validate(scope, &target.path)?;
    }
    let path = target.path.clone();

    // Fixed caches keep their directory so the owning tool finds it next
    // run; build artifacts are recreated wholesale, so the directory goes too.
    match rule.kind {
        Kind::Fixed => remove::contents(&target.path).map_err(|source| CleanError::Empty { path, source }),
        Kind::Artifact => remove::tree(&target.path).map_err(|source| CleanError::Remove { path, source }),
        Kind::Temp => temp::clear(&target.path, SystemTime::now()).map_err(|source| CleanError::Empty { path, source }),
        Kind::Prune => container::prune(&target.path, rule.commands),
    }
}

/// Deletes every target in one group concurrently and returns the bytes
/// freed with any per target failures. One failure never stops the rest.
pub fn group(scope: &Scope, group: &Group) -> (u64, Vec<CleanError>) {
    let results: Vec<(u64, Option<CleanError>)> = group
        .targets
        .par_iter()
        .map(|t| match remove_target(scope, &group.rule, t) {
            Ok(()) => (t.size, None),
            Err(e) => (0, Some(e)),
        })
        .collect();

    let freed = results.iter().map(|(n, _)| n).sum();
    let failures = results.into_iter().filter_map(|(_, e)| e).collect();
    (freed, failures)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mock_dir(parts: &[&Path]) -> PathBuf {
        let path: PathBuf = parts.iter().collect();
        fs::create_dir_all(&path).unwrap();
        fs::write(path.join("blob"), vec![0u8; 2048]).unwrap();
        path
    }

    fn home_scope(home: &Path) -> Scope {
        Scope { home: home.to_path_buf(), volumes: Vec::new(), temp: Vec::new() }
    }

    fn rule(kind: Kind) -> Rule {
        Rule {
            id: "test",
            description: "",
            kind,
            dir: "",
            marker: "",
            roots: Vec::new(),
            prune: Vec::new(),
            paths: Vec::new(),
            commands: &[],
            df: &[],
            safety: crate::types::Safety::Safe,
            regen: crate::types::Regen::Run(""),
        }
    }

    #[test]
    fn validate_rejects_home_itself() {
        let home = tempfile::tempdir().unwrap();
        let err = validate(&home_scope(home.path()), home.path());
        assert!(matches!(err, Err(CleanError::Protected(_))), "{err:?}");
    }

    #[test]
    fn validate_rejects_protected_names() {
        let home = tempfile::tempdir().unwrap();
        let docs = mock_dir(&[home.path(), Path::new("Documents")]);
        let err = validate(&home_scope(home.path()), &docs);
        assert!(matches!(err, Err(CleanError::Protected(_))), "{err:?}");
    }

    #[test]
    fn validate_rejects_outside_home() {
        let (home, other) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let outside = mock_dir(&[other.path(), Path::new("elsewhere")]);
        let err = validate(&home_scope(home.path()), &outside);
        assert!(matches!(err, Err(CleanError::OutsideHome(_))), "{err:?}");
    }

    #[test]
    fn validate_rejects_symlink() {
        let home = tempfile::tempdir().unwrap();
        let real = mock_dir(&[home.path(), Path::new("real")]);
        let link = home.path().join("link");
        std::os::unix::fs::symlink(&real, &link).unwrap();
        let err = validate(&home_scope(home.path()), &link);
        assert!(matches!(err, Err(CleanError::Symlink(_))), "{err:?}");
    }

    #[test]
    fn resolve_accepts_only_what_a_scan_could_offer() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().join("Code");
        let target = mock_dir(&[&root, Path::new("app/target")]);
        fs::write(root.join("app/Cargo.toml"), "").unwrap();
        let stray = mock_dir(&[&root, Path::new("notes/target")]);
        let cache = mock_dir(&[home.path(), Path::new("Library/Caches/pip")]);

        let mut artifact = rule(Kind::Artifact);
        artifact.dir = "target";
        artifact.marker = "Cargo.toml";
        artifact.roots = vec![root.clone()];
        let mut fixed = rule(Kind::Fixed);
        fixed.paths = vec![cache.clone()];
        let rules = [artifact, fixed];

        assert!(resolve(&rules, &[], &target).is_some_and(|r| r.kind == Kind::Artifact));
        assert!(resolve(&rules, &[], &cache).is_some_and(|r| r.kind == Kind::Fixed));
        assert!(resolve(&rules, &[], &stray).is_none(), "no marker beside it");
        assert!(resolve(&rules, &[], home.path()).is_none());
        assert!(resolve(&rules, std::slice::from_ref(&target), &target).is_none(), "kept");
        assert!(resolve(&rules, &[], &cache.join("sub")).is_none());
    }

    // Paths the walker would never reach are refused even with a marker.
    #[test]
    fn resolve_refuses_what_the_walk_skips() {
        let home = tempfile::tempdir().unwrap();
        let root = home.path().to_path_buf();
        let project = |rel: &str| {
            let dir = root.join(rel);
            fs::create_dir_all(dir.join("node_modules")).unwrap();
            fs::write(dir.join("package.json"), "{}").unwrap();
            dir.join("node_modules")
        };
        let ok = project("Code/app");
        let hidden = project(".nvm/versions/tool");
        let in_git = project("Code/app2/.git/hooks");
        let nested = project("Code/app/node_modules/dep");

        let mut r = rule(Kind::Artifact);
        r.dir = "node_modules";
        r.marker = "package.json";
        r.roots = vec![root.clone()];
        let rules = [r];

        assert!(resolve(&rules, &[], &ok).is_some());
        assert!(resolve(&rules, &[], &hidden).is_none(), "hidden folder under the root");
        assert!(resolve(&rules, &[], &in_git).is_none(), "inside .git");
        assert!(resolve(&rules, &[], &nested).is_none(), "inside another match");
    }

    #[test]
    fn validate_allows_attached_disk() {
        let (home, disk) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let target = mock_dir(&[disk.path(), Path::new("proj/target")]);
        let scope = Scope { home: home.path().to_path_buf(), volumes: vec![disk.path().to_path_buf()], temp: Vec::new() };

        assert!(validate(&scope, &target).is_ok());
        let err = validate(&scope, disk.path());
        assert!(matches!(err, Err(CleanError::OutsideHome(_))), "{err:?}");
    }

    // A temp dir is allowed as a whole, never anything inside it.
    #[test]
    fn validate_allows_temp_dir_only() {
        let (home, tmp) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        let inner = mock_dir(&[tmp.path(), Path::new("inner")]);
        let scope = Scope { home: home.path().to_path_buf(), volumes: Vec::new(), temp: vec![tmp.path().to_path_buf()] };

        assert!(validate(&scope, tmp.path()).is_ok());
        let err = validate(&scope, &inner);
        assert!(matches!(err, Err(CleanError::OutsideHome(_))), "{err:?}");
    }

    #[test]
    fn group_sweeps_only_stale_temp_entries() {
        let (home, tmp) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
        fs::write(tmp.path().join("fresh.log"), b"x").unwrap();
        let scope = Scope { home: home.path().to_path_buf(), volumes: Vec::new(), temp: vec![tmp.path().to_path_buf()] };
        let g = Group {
            rule: rule(Kind::Temp),
            targets: vec![Target { path: tmp.path().to_path_buf(), size: 1 }],
            size: 1,
        };

        let (_, failures) = group(&scope, &g);
        assert!(failures.is_empty(), "{failures:?}");
        assert!(tmp.path().join("fresh.log").exists(), "fresh temp file removed");
    }

    #[test]
    fn prune_target_runs_the_rule_commands() {
        use std::os::unix::fs::PermissionsExt;

        let home = tempfile::tempdir().unwrap();
        let log = home.path().join("log");
        let bin = home.path().join("docker");
        fs::write(&bin, format!("#!/bin/sh\necho \"$@\" >> {}\n", log.display())).unwrap();
        fs::set_permissions(&bin, fs::Permissions::from_mode(0o755)).unwrap();

        let mut r = rule(Kind::Prune);
        r.paths = vec![bin.clone()];
        r.commands = &[&["image", "prune", "-af"]];
        assert!(resolve(std::slice::from_ref(&r), &[], &bin).is_some());

        remove_target(&home_scope(home.path()), &r, &Target { path: bin, size: 0 }).unwrap();
        assert_eq!(fs::read_to_string(&log).unwrap(), "image prune -af\n");
    }

    #[test]
    fn group_removes_artifact_directory() {
        let home = tempfile::tempdir().unwrap();
        let target = mock_dir(&[home.path(), Path::new("Code/app/target")]);
        let g = Group {
            rule: rule(Kind::Artifact),
            targets: vec![Target { path: target.clone(), size: 2048 }],
            size: 2048,
        };

        let (freed, failures) = group(&home_scope(home.path()), &g);
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(freed, 2048);
        assert!(!target.exists());
    }

    #[test]
    fn group_empties_fixed_directory_but_keeps_it() {
        let home = tempfile::tempdir().unwrap();
        let cache = mock_dir(&[home.path(), Path::new("Library/Caches/pip")]);
        let g = Group {
            rule: rule(Kind::Fixed),
            targets: vec![Target { path: cache.clone(), size: 2048 }],
            size: 2048,
        };

        let (_, failures) = group(&home_scope(home.path()), &g);
        assert!(failures.is_empty(), "{failures:?}");
        assert_eq!(fs::read_dir(&cache).unwrap().count(), 0);
    }

    #[test]
    fn group_reports_failure_without_stopping() {
        let home = tempfile::tempdir().unwrap();
        let good = mock_dir(&[home.path(), Path::new("Code/app/target")]);
        let bad = home.path().join("Code/gone/target");
        let g = Group {
            rule: rule(Kind::Artifact),
            targets: vec![Target { path: bad, size: 999 }, Target { path: good.clone(), size: 2048 }],
            size: 3047,
        };

        let (freed, failures) = group(&home_scope(home.path()), &g);
        assert_eq!(failures.len(), 1);
        assert_eq!(freed, 2048);
        assert!(!good.exists(), "good target survived a sibling failure");
    }
}
