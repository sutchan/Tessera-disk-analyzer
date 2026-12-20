//! Atomic text-file persistence for small user settings.
//!
//! Write to a sibling temp file, then replace the target with a backup/rollback
//! sequence so neither the old nor the new file is lost when a rename fails.
//! The cache snapshot writer reuses [`commit_file`] for the same guarantee.

use std::fs::File;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static COMMIT_SEQ: AtomicU64 = AtomicU64::new(0);

pub fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let tmp = temp_sibling(path, "tmp");
    {
        let mut file = File::create(&tmp)?;
        file.write_all(bytes)?;
        file.flush()?;
    }
    let result = commit_file(&tmp, path);
    if result.is_err() {
        // `commit_file` never deletes the temp file; without this the failed
        // payload would linger next to the settings file forever.
        let _ = std::fs::remove_file(&tmp);
    }
    result
}

/// Moves a fully written temp file into place without ever discarding the old
/// target before the replacement is known to have succeeded.
///
/// On platforms where `rename` refuses to replace an existing target, the old
/// file is first moved to a unique backup name. If installing the new file then
/// fails, the backup is moved back. The caller owns `tmp` on failure and may
/// remove it; this function never deletes it silently.
pub fn commit_file(tmp: &Path, path: &Path) -> io::Result<()> {
    commit_with(tmp, path, |from: &Path, to: &Path| {
        std::fs::rename(from, to)
    })
}

fn commit_with<F>(tmp: &Path, path: &Path, rename: F) -> io::Result<()>
where
    F: for<'a, 'b> Fn(&'a Path, &'b Path) -> io::Result<()>,
{
    if rename(tmp, path).is_ok() {
        return Ok(());
    }
    if !path.exists() {
        return Err(io::Error::other("rename failed for a missing target"));
    }
    let backup = backup_sibling(path);
    if rename(path, &backup).is_err() {
        // Old file is untouched; report the original install failure.
        return Err(io::Error::other(
            "rename failed and the old file could not be backed up",
        ));
    }
    if let Err(install_error) = rename(tmp, path) {
        // Roll back. If rollback also fails the data is still on disk under
        // `backup`, so nothing is silently lost.
        let _ = rename(&backup, path);
        return Err(install_error);
    }
    let _ = std::fs::remove_file(&backup);
    Ok(())
}

fn temp_sibling(path: &Path, kind: &str) -> PathBuf {
    let seq = COMMIT_SEQ.fetch_add(1, Ordering::Relaxed);
    let mut name = path.as_os_str().to_os_string();
    name.push(format!(".{}-{}-{}", kind, std::process::id(), seq));
    PathBuf::from(name)
}

fn backup_sibling(path: &Path) -> PathBuf {
    temp_sibling(path, "bak")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(name: &str) -> PathBuf {
        let path =
            std::env::temp_dir().join(format!("tessera-persist-{}-{}", std::process::id(), name));
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).unwrap();
        path
    }

    #[test]
    fn writes_and_replaces_content() {
        let dir = dir("replace");
        let path = dir.join("settings.txt");
        write_atomic(&path, b"first").expect("write");
        assert_eq!(std::fs::read(&path).unwrap(), b"first");
        write_atomic(&path, b"second").expect("replace");
        assert_eq!(std::fs::read(&path).unwrap(), b"second");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn rename_failure_keeps_old_file_when_backup_fails() {
        let dir = dir("backup-fails");
        let path = dir.join("settings.txt");
        std::fs::write(&path, b"original").unwrap();
        let tmp = dir.join("settings.txt.tmp");
        std::fs::write(&tmp, b"replacement").unwrap();

        let err = commit_with(&tmp, &path, |_: &Path, _: &Path| {
            Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"))
        })
        .unwrap_err();

        assert_eq!(err.kind(), io::ErrorKind::Other);
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn failed_install_rolls_back_to_old_file() {
        let dir = dir("rollback");
        let path = dir.join("settings.txt");
        std::fs::write(&path, b"original").unwrap();
        let tmp = dir.join("settings.txt.tmp");
        std::fs::write(&tmp, b"replacement").unwrap();

        let attempts = std::cell::Cell::new(0);
        let err = commit_with(&tmp, &path, |from: &Path, to: &Path| {
            let n = attempts.get();
            attempts.set(n + 1);
            // 0: install fails, 1: backup succeeds, 2: second install fails,
            // 3: rollback succeeds.
            if n == 0 || n == 2 {
                Err(io::Error::new(io::ErrorKind::PermissionDenied, "denied"))
            } else {
                std::fs::rename(from, to)
            }
        })
        .unwrap_err();

        assert_eq!(err.kind(), io::ErrorKind::PermissionDenied);
        assert_eq!(std::fs::read(&path).unwrap(), b"original");
        assert!(attempts.get() >= 4);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
