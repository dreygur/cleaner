use std::collections::BTreeMap;
use std::ffi::{CString, OsStr};
use std::fs;
use std::mem::MaybeUninit;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use super::is_backup;

/// The kernel's mount table for this process.
const MOUNTS: &str = "/proc/self/mounts";

/// Desktops mount removable drives under /media or /run/media/<user>, and
/// fixed data disks usually sit under /mnt.
const MOUNT_DIRS: &[&str] = &["/media", "/run/media", "/mnt"];

/// Filesystems that live on a local block device. Anything else is a
/// network share (nfs, cifs, sshfs), memory (tmpfs) or an image (squashfs),
/// and walking it would be slow or pointless.
const LOCAL_FS: &[&str] = &[
    "ext2", "ext3", "ext4", "xfs", "btrfs", "bcachefs", "f2fs", "zfs", "jfs",
    "vfat", "exfat", "ntfs", "ntfs3", "fuseblk", "hfsplus",
];

const READ_ONLY: &str = "ro";

/// The kernel writes space, tab, newline and backslash in a mount point as
/// a backslash and three octal digits.
const ESCAPE_LEN: usize = 4;
const OCTAL: u32 = 8;

struct Mount {
    point: PathBuf,
    fs: String,
    read_only: bool,
}

/// Bytes available to an unprivileged user on the filesystem holding path.
pub fn free_bytes(path: &Path) -> Option<u64> {
    let c = CString::new(path.as_os_str().as_bytes()).ok()?;
    let mut st = MaybeUninit::<libc::statvfs>::uninit();
    // SAFETY: c is a valid NUL terminated string and st is written in full
    // by statvfs when it returns 0.
    if unsafe { libc::statvfs(c.as_ptr(), st.as_mut_ptr()) } != 0 {
        return None;
    }
    let st = unsafe { st.assume_init() };
    Some(st.f_bavail * st.f_frsize)
}

fn octal(digits: &[u8]) -> Option<u8> {
    let text = std::str::from_utf8(digits).ok()?;
    u8::from_str_radix(text, OCTAL).ok()
}

fn unescape(field: &str) -> PathBuf {
    let raw = field.as_bytes();
    let mut out = Vec::with_capacity(raw.len());
    let mut i = 0;
    while i < raw.len() {
        let code = raw.get(i + 1..i + ESCAPE_LEN).filter(|_| raw[i] == b'\\').and_then(octal);
        match code {
            Some(b) => {
                out.push(b);
                i += ESCAPE_LEN;
            }
            None => {
                out.push(raw[i]);
                i += 1;
            }
        }
    }
    PathBuf::from(OsStr::from_bytes(&out))
}

/// One mount per point. A later line for the same point is a mount stacked
/// on top, which is the one a path there reaches.
fn parse(table: &str) -> BTreeMap<PathBuf, Mount> {
    let mut mounts = BTreeMap::new();
    for line in table.lines() {
        let fields: Vec<&str> = line.split_whitespace().collect();
        let [_, point, fs, options, ..] = fields[..] else {
            continue;
        };
        let point = unescape(point);
        let read_only = options.split(',').any(|o| o == READ_ONLY);
        mounts.insert(point.clone(), Mount { point, fs: fs.to_string(), read_only });
    }
    mounts
}

fn under_mount_dir(point: &Path) -> bool {
    MOUNT_DIRS
        .iter()
        .any(|d| point.strip_prefix(d).is_ok_and(|rel| !rel.as_os_str().is_empty()))
}

/// Mount points of local, writable disks in a mount table, sorted. The
/// root filesystem, network shares, memory filesystems and read only
/// mounts are left out.
fn disks_in(table: &str) -> Vec<PathBuf> {
    parse(table)
        .into_values()
        .filter(|m| under_mount_dir(&m.point))
        .filter(|m| LOCAL_FS.contains(&m.fs.as_str()) && !m.read_only)
        .map(|m| m.point)
        .collect()
}

/// Every cleanable disk mounted under the usual mount directories, minus
/// backup destinations.
pub fn disks() -> Vec<PathBuf> {
    let Ok(table) = fs::read_to_string(MOUNTS) else {
        return Vec::new();
    };
    disks_in(&table)
        .into_iter()
        .filter(|root| !is_backup(root))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const TABLE: &str = "\
/dev/nvme0n1p2 / ext4 rw,relatime 0 0
tmpfs /tmp tmpfs rw,nosuid 0 0
/dev/sda1 /mnt/extra ext4 rw,relatime 0 0
/dev/sdb1 /run/media/me/My\\040Disk exfat rw,nosuid 0 0
/dev/sdc1 /media/me/cdrom iso9660 ro 0 0
/dev/sdd1 /media/me/locked ext4 ro,relatime 0 0
server:/share /mnt/nfs nfs4 rw 0 0
tmpfs /mnt tmpfs rw 0 0
/dev/sde1 /mnt/stacked ext4 rw 0 0
server:/share /mnt/stacked nfs4 rw 0 0
";

    #[test]
    fn disks_in_keeps_local_writable_mounts_only() {
        let got = disks_in(TABLE);
        let want: Vec<PathBuf> = ["/mnt/extra", "/run/media/me/My Disk"].iter().map(PathBuf::from).collect();
        assert_eq!(got, want);
    }

    #[test]
    fn unescape_reads_octal_escapes() {
        assert_eq!(unescape("/a\\040b\\011c\\134d"), PathBuf::from("/a b\tc\\d"));
        assert_eq!(unescape("/plain"), PathBuf::from("/plain"));
        assert_eq!(unescape("/bad\\9x"), PathBuf::from("/bad\\9x"));
    }

    #[test]
    fn free_bytes_reads_a_real_filesystem() {
        assert!(free_bytes(Path::new("/")).is_some());
        assert!(free_bytes(Path::new("/no/such/path")).is_none());
    }
}
