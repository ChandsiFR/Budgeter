//! Local JSON persistence: load decision tree, atomic save, backup recovery.

use crate::model::BudgetData;
use directories::ProjectDirs;
use std::fmt;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::SystemTime;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoadNotice {
    RecoveredFromBackup,
}

#[derive(Debug)]
pub enum LoadOutcome {
    Fresh,
    Loaded {
        data: BudgetData,
        notice: Option<LoadNotice>,
    },
    UnsupportedVersion {
        found: u32,
        path: PathBuf,
    },
    Unreadable {
        message: String,
        path: PathBuf,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum StorageError {
    Io(String),
    InvalidData(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Io(message) => write!(f, "{message}"),
            StorageError::InvalidData(message) => write!(f, "{message}"),
        }
    }
}

impl std::error::Error for StorageError {}

fn append_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut os = path.as_os_str().to_os_string();
    os.push(suffix);
    PathBuf::from(os)
}

fn backup_path(path: &Path) -> PathBuf {
    append_suffix(path, ".bak")
}

fn tmp_path(path: &Path) -> PathBuf {
    append_suffix(path, ".tmp")
}

static NEXT_TMP: AtomicU64 = AtomicU64::new(0);

/// Unique per-write temp path, so two processes or threads saving at once
/// never share a temp file.
fn unique_tmp_path(path: &Path, tag: &str) -> PathBuf {
    let n = NEXT_TMP.fetch_add(1, Ordering::Relaxed);
    append_suffix(path, &format!(".{tag}.tmp-{}-{n}", std::process::id()))
}

/// Stamp of a file: byte length plus modification time.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FileStamp {
    pub len: u64,
    pub modified: SystemTime,
}

/// Stamp of the file at `path`, or `None` when it is missing or unreadable.
pub fn file_stamp(path: &Path) -> Option<FileStamp> {
    let meta = fs::metadata(path).ok()?;
    Some(FileStamp {
        len: meta.len(),
        modified: meta.modified().ok()?,
    })
}

/// Read and validate only the primary file; never recovers, backs up or writes.
pub fn read_primary(path: &Path) -> Option<BudgetData> {
    let bytes = fs::read(path).ok()?;
    match parse_budget_bytes(&bytes) {
        ParsedFile::Valid(data) => Some(data),
        _ => None,
    }
}

/// Held for as long as the exclusive cross-process lock must stay alive.
/// Dropping the guard (or process exit) releases the OS lock.
pub struct FileLock {
    _file: fs::File,
}

/// Take an exclusive OS lock on `<path>.lock`. This serializes
/// read-modify-write between the desktop app and the companion server.
pub fn lock_exclusive(path: &Path) -> Result<FileLock, StorageError> {
    let lock_path = append_suffix(path, ".lock");
    if let Some(parent) = lock_path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| {
            StorageError::Io(format!("Could not create {}: {error}", parent.display()))
        })?;
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(&lock_path)
        .map_err(|error| {
            StorageError::Io(format!("Could not open {}: {error}", lock_path.display()))
        })?;
    file.lock().map_err(|error| {
        StorageError::Io(format!("Could not lock {}: {error}", lock_path.display()))
    })?;
    Ok(FileLock { _file: file })
}

/// `%APPDATA%\Budgeter\budget.json` on Windows (or the platform equivalent).
pub fn data_file_path() -> PathBuf {
    ProjectDirs::from("", "", "Budgeter")
        .map(|dirs| dirs.data_dir().join("budget.json"))
        .unwrap_or_else(|| PathBuf::from("budget.json"))
}

enum ParsedFile {
    Valid(BudgetData),
    Newer(u32),
    Corrupt(String),
}

fn parse_budget_bytes(bytes: &[u8]) -> ParsedFile {
    let value: serde_json::Value = match serde_json::from_slice(bytes) {
        Ok(value) => value,
        Err(error) => return ParsedFile::Corrupt(format!("invalid JSON: {error}")),
    };
    let Some(object) = value.as_object() else {
        return ParsedFile::Corrupt("the file is not a JSON object".to_string());
    };
    let Some(version_value) = object.get("version") else {
        return ParsedFile::Corrupt("the file has no version".to_string());
    };
    let Some(version) = version_value.as_u64() else {
        return ParsedFile::Corrupt("the version is not an integer".to_string());
    };
    let Ok(version) = u32::try_from(version) else {
        return ParsedFile::Corrupt("the version number is out of range".to_string());
    };

    if version > 1 {
        return ParsedFile::Newer(version);
    }
    if version != 1 {
        return ParsedFile::Corrupt(format!("unsupported budget version {version}"));
    }

    let data: BudgetData = match serde_json::from_value(value) {
        Ok(data) => data,
        Err(error) => return ParsedFile::Corrupt(format!("invalid budget shape: {error}")),
    };
    match data.validate() {
        Ok(()) => ParsedFile::Valid(data),
        Err(error) => ParsedFile::Corrupt(format!("invalid budget: {error}")),
    }
}

/// Load the primary file using the spec §9 decision tree.
///
/// Never writes anything unless the primary is missing/corrupt and the backup
/// is a valid v1 budget (then the primary is restored from that backup). A
/// newer-version primary or backup is never overwritten.
pub fn load(path: &Path) -> LoadOutcome {
    let mut primary_missing = false;

    match fs::read(path) {
        Ok(bytes) => match parse_budget_bytes(&bytes) {
            ParsedFile::Valid(data) => {
                let _ = fs::remove_file(tmp_path(path));
                return LoadOutcome::Loaded { data, notice: None };
            }
            ParsedFile::Newer(found) => {
                return LoadOutcome::UnsupportedVersion {
                    found,
                    path: path.to_path_buf(),
                };
            }
            ParsedFile::Corrupt(_) => {
                // Fall through to the backup.
            }
        },
        Err(error) if error.kind() == io::ErrorKind::NotFound => primary_missing = true,
        Err(error) => {
            return LoadOutcome::Unreadable {
                message: format!("Could not read {}: {error}", path.display()),
                path: path.to_path_buf(),
            };
        }
    }

    let backup = backup_path(path);
    let backup_bytes = match fs::read(&backup) {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            return if primary_missing {
                LoadOutcome::Fresh
            } else {
                LoadOutcome::Unreadable {
                    message: format!(
                        "{} could not be read and no backup was found.",
                        path.display()
                    ),
                    path: path.to_path_buf(),
                }
            };
        }
        Err(error) => {
            return LoadOutcome::Unreadable {
                message: format!("Could not read backup {}: {error}", backup.display()),
                path: path.to_path_buf(),
            };
        }
    };

    match parse_budget_bytes(&backup_bytes) {
        ParsedFile::Valid(data) => {
            if let Err(error) = write_atomic(path, &backup_bytes) {
                return LoadOutcome::Unreadable {
                    message: format!("The backup is valid, but restoring it failed: {error}"),
                    path: path.to_path_buf(),
                };
            }
            LoadOutcome::Loaded {
                data,
                notice: Some(LoadNotice::RecoveredFromBackup),
            }
        }
        ParsedFile::Newer(found) => LoadOutcome::Unreadable {
            message: format!(
                "The backup was saved by a newer version of Budgeter (version {found}). Nothing has been changed."
            ),
            path: path.to_path_buf(),
        },
        ParsedFile::Corrupt(reason) => LoadOutcome::Unreadable {
            message: format!("The backup could not be read either: {reason}"),
            path: path.to_path_buf(),
        },
    }
}

/// Write bytes atomically: temp file in the same directory, flush + sync, then
/// rename over the destination. Removes the temp file on failure.
fn write_atomic(path: &Path, bytes: &[u8]) -> Result<(), StorageError> {
    let tmp = unique_tmp_path(path, "write");
    let result = (|| -> io::Result<()> {
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            fs::create_dir_all(parent)?;
        }
        let mut file = fs::File::create(&tmp)?;
        file.write_all(bytes)?;
        file.flush()?;
        file.sync_all()?;
        drop(file);
        fs::rename(&tmp, path)?;
        Ok(())
    })();

    if result.is_err() {
        let _ = fs::remove_file(&tmp);
    }
    result.map_err(|error| StorageError::Io(format!("Could not write {}: {error}", path.display())))
}

/// Validate and atomically save the budget. Copies the existing primary to
/// `.bak` first; a missing primary creates no backup. Invalid data writes
/// nothing.
pub fn save(path: &Path, data: &BudgetData) -> Result<(), StorageError> {
    data.validate()
        .map_err(|error| StorageError::InvalidData(error.to_string()))?;
    let bytes = serde_json::to_vec_pretty(data)
        .map_err(|error| StorageError::InvalidData(error.to_string()))?;

    if let Some(parent) = path.parent()
        && !parent.as_os_str().is_empty()
    {
        fs::create_dir_all(parent).map_err(|error| {
            StorageError::Io(format!("Could not create {}: {error}", parent.display()))
        })?;
    }

    if path.exists() {
        let backup = backup_path(path);
        let backup_tmp = unique_tmp_path(path, "bak");
        let result = fs::copy(path, &backup_tmp).and_then(|_| fs::rename(&backup_tmp, &backup));
        if let Err(error) = result {
            let _ = fs::remove_file(&backup_tmp);
            return Err(StorageError::Io(format!(
                "Could not back up the existing budget: {error}"
            )));
        }
    }

    write_atomic(path, &bytes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lifecycle::ensure_open_month;
    use crate::model::BudgetData;
    use chrono::NaiveDate;
    use std::ffi::OsStr;
    use std::fs;
    use tempfile::tempdir;

    fn date(y: i32, m: u32, d: u32) -> NaiveDate {
        NaiveDate::from_ymd_opt(y, m, d).expect("valid test date")
    }

    fn budget_with_salary(salary_cents: i64) -> BudgetData {
        let mut data = BudgetData::new_empty();
        ensure_open_month(&mut data, date(2026, 12, 27));
        let salary_id = data.open_month().income[0].id;
        data.open_month_mut()
            .set_income_amount(salary_id, salary_cents)
            .unwrap();
        data
    }

    fn budget_a() -> BudgetData {
        budget_with_salary(185000)
    }

    fn budget_b() -> BudgetData {
        let mut data = budget_with_salary(190050);
        let id = data.alloc_id();
        data.open_month_mut()
            .add_bill(id, "Rent", 65000, Some(1), true)
            .unwrap();
        data
    }

    fn bak(path: &Path) -> PathBuf {
        let mut os = path.as_os_str().to_os_string();
        os.push(".bak");
        PathBuf::from(os)
    }

    fn tmp(path: &Path) -> PathBuf {
        let mut os = path.as_os_str().to_os_string();
        os.push(".tmp");
        PathBuf::from(os)
    }

    fn load_loaded(outcome: LoadOutcome) -> (BudgetData, Option<LoadNotice>) {
        match outcome {
            LoadOutcome::Loaded { data, notice } => (data, notice),
            other => panic!("expected Loaded, got {other:?}"),
        }
    }

    #[test]
    fn data_file_path_ends_with_budget_json() {
        let path = data_file_path();
        assert_eq!(path.file_name(), Some(OsStr::new("budget.json")));
        assert_eq!(
            path.parent().and_then(|parent| parent.file_name()),
            Some(OsStr::new("data")),
            "ProjectDirs::data_dir() adds a data subfolder on Windows"
        );
        assert_eq!(
            path.parent()
                .and_then(|parent| parent.parent())
                .and_then(|root| root.file_name()),
            Some(OsStr::new("Budgeter"))
        );
    }

    #[test]
    fn both_missing_is_fresh() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        assert!(matches!(load(&path), LoadOutcome::Fresh));
        assert!(!path.exists());
        assert!(!bak(&path).exists());
    }

    #[test]
    fn roundtrip_and_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let a = budget_a();
        let b = budget_b();

        save(&path, &a).unwrap();
        assert!(path.exists());
        assert!(!bak(&path).exists());
        assert!(!tmp(&path).exists());
        let a_bytes = fs::read(&path).unwrap();
        assert_eq!(a_bytes, serde_json::to_vec_pretty(&a).unwrap());

        save(&path, &b).unwrap();
        assert!(!tmp(&path).exists());
        assert_eq!(fs::read(bak(&path)).unwrap(), a_bytes);

        let (loaded, notice) = load_loaded(load(&path));
        assert_eq!(loaded, b);
        assert_eq!(notice, None);
        assert_eq!(
            fs::read(&path).unwrap(),
            serde_json::to_vec_pretty(&b).unwrap()
        );
    }

    #[test]
    fn corrupt_primary_recovers_from_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let a = budget_a();
        let b = budget_b();
        save(&path, &a).unwrap();
        save(&path, &b).unwrap();
        fs::write(&path, "{not json").unwrap();
        let backup_before = fs::read(bak(&path)).unwrap();

        let (loaded, notice) = load_loaded(load(&path));
        assert_eq!(loaded, a);
        assert_eq!(notice, Some(LoadNotice::RecoveredFromBackup));
        assert_eq!(fs::read(&path).unwrap(), backup_before);
        assert_eq!(fs::read(bak(&path)).unwrap(), backup_before);
    }

    #[test]
    fn missing_primary_with_valid_backup_recovers() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let a = budget_a();
        let b = budget_b();
        save(&path, &a).unwrap();
        save(&path, &b).unwrap();
        let backup_before = fs::read(bak(&path)).unwrap();
        fs::remove_file(&path).unwrap();

        let (loaded, notice) = load_loaded(load(&path));
        assert_eq!(loaded, a);
        assert_eq!(notice, Some(LoadNotice::RecoveredFromBackup));
        assert_eq!(fs::read(&path).unwrap(), backup_before);
    }

    #[test]
    fn newer_version_primary_refused_without_writes() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        save(&path, &budget_a()).unwrap();
        save(&path, &budget_b()).unwrap();
        fs::write(&path, r#"{"version":2,"anything":true}"#).unwrap();
        let primary_before = fs::read(&path).unwrap();
        let backup_before = fs::read(bak(&path)).unwrap();

        match load(&path) {
            LoadOutcome::UnsupportedVersion {
                found,
                path: reported,
            } => {
                assert_eq!(found, 2);
                assert_eq!(reported, path);
            }
            other => panic!("expected UnsupportedVersion, got {other:?}"),
        }
        assert_eq!(fs::read(&path).unwrap(), primary_before);
        assert_eq!(fs::read(bak(&path)).unwrap(), backup_before);
    }

    #[test]
    fn newer_version_backup_with_missing_primary_unreadable() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        save(&path, &budget_a()).unwrap();
        save(&path, &budget_b()).unwrap();
        fs::remove_file(&path).unwrap();
        fs::write(bak(&path), r#"{"version":3}"#).unwrap();
        let backup_before = fs::read(bak(&path)).unwrap();

        assert!(matches!(load(&path), LoadOutcome::Unreadable { .. }));
        assert!(!path.exists());
        assert_eq!(fs::read(bak(&path)).unwrap(), backup_before);
    }

    #[test]
    fn corrupt_primary_without_backup_is_unreadable_and_untouched() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        fs::write(&path, "{ definitely not json").unwrap();
        let before = fs::read(&path).unwrap();

        assert!(matches!(load(&path), LoadOutcome::Unreadable { .. }));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(!bak(&path).exists());
        assert!(!tmp(&path).exists());
    }

    #[test]
    fn missing_primary_with_corrupt_backup_is_unreadable() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        fs::write(bak(&path), "{ nope").unwrap();
        let before = fs::read(bak(&path)).unwrap();

        assert!(matches!(load(&path), LoadOutcome::Unreadable { .. }));
        assert!(!path.exists());
        assert_eq!(fs::read(bak(&path)).unwrap(), before);
        assert!(!tmp(&path).exists());
    }

    #[test]
    fn invalid_invariants_primary_recovers_from_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let a = budget_a();
        save(&path, &a).unwrap();
        save(&path, &budget_b()).unwrap();

        let mut value: serde_json::Value =
            serde_json::from_slice(&fs::read(&path).unwrap()).unwrap();
        value["next_id"] = serde_json::json!(0);
        fs::write(&path, serde_json::to_vec_pretty(&value).unwrap()).unwrap();

        let (loaded, notice) = load_loaded(load(&path));
        assert_eq!(loaded, a);
        assert_eq!(notice, Some(LoadNotice::RecoveredFromBackup));
    }

    #[test]
    fn non_v1_versions_unreadable() {
        for content in [r#"{"version":0}"#, r#"{"version":"1"}"#] {
            let dir = tempdir().unwrap();
            let path = dir.path().join("budget.json");
            fs::write(&path, content).unwrap();

            assert!(
                matches!(load(&path), LoadOutcome::Unreadable { .. }),
                "content: {content}"
            );
            assert_eq!(fs::read_to_string(&path).unwrap(), content);
            assert!(!bak(&path).exists());
            assert!(!tmp(&path).exists());
        }
    }

    #[test]
    fn stale_tmp_removed_only_on_loaded() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let a = budget_a();
        save(&path, &a).unwrap();
        fs::write(tmp(&path), "stale").unwrap();

        let (loaded, notice) = load_loaded(load(&path));
        assert_eq!(loaded, a);
        assert_eq!(notice, None);
        assert!(!tmp(&path).exists());

        fs::write(&path, "{ broken").unwrap();
        fs::write(tmp(&path), "stale").unwrap();
        assert!(matches!(load(&path), LoadOutcome::Unreadable { .. }));
        assert!(tmp(&path).exists());
    }

    #[test]
    fn valid_primary_ignores_corrupt_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let a = budget_a();
        save(&path, &a).unwrap();
        fs::write(bak(&path), "{ broken backup").unwrap();

        let (loaded, notice) = load_loaded(load(&path));
        assert_eq!(loaded, a);
        assert_eq!(notice, None);
    }

    #[test]
    fn save_errors_are_returned_not_panicked() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");

        let mut invalid = budget_with_salary(100000);
        invalid.next_id = 1;
        assert!(matches!(
            save(&path, &invalid),
            Err(StorageError::InvalidData(_))
        ));
        assert!(!path.exists());
        assert!(!bak(&path).exists());
        assert!(!tmp(&path).exists());

        // Pre-existing primary is untouched when the new data is invalid.
        let a = budget_a();
        save(&path, &a).unwrap();
        let before = fs::read(&path).unwrap();
        assert!(matches!(
            save(&path, &invalid),
            Err(StorageError::InvalidData(_))
        ));
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(!bak(&path).exists());

        // Primary path is a directory: save fails cleanly, no panic.
        let dir_path = dir.path().join("dir-budget");
        fs::create_dir(&dir_path).unwrap();
        assert!(matches!(
            save(&dir_path, &budget_b()),
            Err(StorageError::Io(_))
        ));
        assert!(dir_path.is_dir());
        assert!(!bak(&dir_path).exists());
        assert!(matches!(load(&dir_path), LoadOutcome::Unreadable { .. }));
    }

    #[test]
    fn file_stamp_and_read_primary_roundtrip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        assert!(file_stamp(&path).is_none());
        assert!(read_primary(&path).is_none());

        let a = budget_a();
        save(&path, &a).unwrap();
        let first = file_stamp(&path).expect("stamp after save");
        assert_eq!(first.len, fs::metadata(&path).unwrap().len());
        assert_eq!(read_primary(&path), Some(a.clone()));

        let b = budget_b();
        save(&path, &b).unwrap();
        let second = file_stamp(&path).expect("stamp after second save");
        assert_ne!(first, second);
        assert_eq!(read_primary(&path), Some(b));

        // Corrupt primary: read_primary returns None and changes nothing.
        fs::write(&path, "{ broken").unwrap();
        let broken = fs::read(&path).unwrap();
        let backup_before = fs::read(bak(&path)).unwrap();
        assert!(read_primary(&path).is_none());
        assert_eq!(fs::read(&path).unwrap(), broken);
        assert_eq!(fs::read(bak(&path)).unwrap(), backup_before);

        // Newer version: None and untouched, no backup created.
        let newer = dir.path().join("newer.json");
        fs::write(&newer, r#"{"version":2}"#).unwrap();
        assert!(read_primary(&newer).is_none());
        assert_eq!(fs::read(&newer).unwrap(), br#"{"version":2}"#);
        assert!(!bak(&newer).exists());
    }

    #[test]
    fn concurrent_atomic_writes_leave_a_valid_primary() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("budget.json");
        let bytes_a = serde_json::to_vec_pretty(&budget_a()).unwrap();
        let bytes_b = serde_json::to_vec_pretty(&budget_b()).unwrap();
        let mut handles = Vec::new();
        for bytes in [bytes_a, bytes_b] {
            let path = path.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..30 {
                    write_atomic(&path, &bytes).unwrap();
                    std::thread::yield_now();
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        let final_data = read_primary(&path).expect("primary must stay a valid budget");
        assert!(final_data == budget_a() || final_data == budget_b());
        let leftovers: Vec<String> = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().to_string_lossy().to_string())
            .filter(|name| name.contains(".tmp"))
            .collect();
        assert!(leftovers.is_empty(), "leftover temp files: {leftovers:?}");
    }

    #[test]
    fn lock_exclusive_serializes_read_modify_write() {
        let dir = tempdir().unwrap();
        let target = dir.path().join("budget.json");
        let counter = dir.path().join("counter.txt");
        let mut handles = Vec::new();
        for _ in 0..2 {
            let target = target.clone();
            let counter = counter.clone();
            handles.push(std::thread::spawn(move || {
                for _ in 0..25 {
                    let _guard = lock_exclusive(&target).unwrap();
                    let n: u32 = fs::read_to_string(&counter)
                        .ok()
                        .and_then(|text| text.trim().parse().ok())
                        .unwrap_or(0);
                    std::thread::sleep(std::time::Duration::from_millis(1));
                    fs::write(&counter, (n + 1).to_string()).unwrap();
                }
            }));
        }
        for handle in handles {
            handle.join().unwrap();
        }
        let final_n: u32 = fs::read_to_string(&counter)
            .unwrap()
            .trim()
            .parse()
            .unwrap();
        assert_eq!(final_n, 50);
        assert!(append_suffix(&target, ".lock").exists());
    }
}
