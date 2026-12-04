use std::fs;
use std::path::Path;

#[cfg(target_os = "linux")]
mod linux;
#[cfg(target_os = "macos")]
mod macos;

#[cfg(target_os = "linux")]
pub use linux::{disks, free_bytes};
#[cfg(target_os = "macos")]
pub use macos::{disks, free_bytes};

/// Sit at the root of a Time Machine destination. Its contents are backups,
/// so a node_modules in there is history, not a build artifact.
const BACKUP_MARKERS: &[&str] = &["Backups.backupdb", ".timemachine"];

fn is_backup(root: &Path) -> bool {
    BACKUP_MARKERS.iter().any(|m| fs::symlink_metadata(root.join(m)).is_ok())
}
