//! Layouts put aside to go back to: one `layout.toml`-form file per layout in a directory, named
//! `{YYYY-MM-DD_HH-MM-SS}_{NNN}.toml`. A file may start with `name = "..."` and `pinned = true`.
//! `.lock` in the directory keeps two writers from interleaving.
use super::{File, Spec, build, write::write};
use std::{
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
    sync::atomic::{AtomicU64, Ordering},
};

pub(crate) struct Entry {
    /// The file name without `.toml`.
    pub stamp: String,
    pub path: PathBuf,
    pub snapshot: Result<Snapshot, String>,
}

#[derive(Debug, PartialEq)]
pub(crate) struct Snapshot {
    pub name: Option<String>,
    pub pinned: bool,
    pub spec: Spec,
}

impl Entry {
    pub(crate) fn name(&self) -> Option<&str> {
        self.snapshot.as_ref().ok()?.name.as_deref()
    }

    pub(crate) fn pinned(&self) -> bool {
        self.snapshot.as_ref().is_ok_and(|snapshot| snapshot.pinned)
    }
}

fn snapshot(text: &str) -> Result<Snapshot, String> {
    let mut table: toml::Table = toml::from_str(text).map_err(|e| e.to_string())?;
    let name = table.remove("name").and_then(|value| match value {
        toml::Value::String(name) if !name.trim().is_empty() => Some(name),
        _ => None,
    });
    let pinned = table.remove("pinned") == Some(toml::Value::Boolean(true));
    let file: File = toml::Value::Table(table)
        .try_into()
        .map_err(|e: toml::de::Error| e.to_string())?;
    Ok(Snapshot {
        name,
        pinned,
        spec: build(file)?,
    })
}

/// Pinned first, then the newest first within the pinned and within the rest. A file that does
/// not read as a layout is listed with the reason.
pub(crate) fn entries(directory: &Path) -> Result<Vec<Entry>, String> {
    let paths = snapshots(directory).map_err(|error| at(directory, error))?;
    let mut entries: Vec<_> = paths
        .into_iter()
        .map(|(_, path)| Entry {
            stamp: path
                .file_stem()
                .unwrap_or_default()
                .to_string_lossy()
                .into(),
            snapshot: fs::read_to_string(&path)
                .map_err(|e| e.to_string())
                .and_then(|text| snapshot(&text))
                .map_err(|error| format!("{}: {error}", path.display())),
            path,
        })
        .collect();
    entries.sort_by(|a, b| (b.pinned(), &b.stamp).cmp(&(a.pinned(), &a.stamp)));
    Ok(entries)
}

/// Keeps `spec` unless a file already holds the same layout.
pub(crate) fn save(directory: &Path, spec: &Spec) -> Result<(), String> {
    save_at(directory, &stamp(&crate::store::timestamp()), spec)
        .map_err(|error| at(directory, error))
}

/// Names `spec`, first putting it into the history when no file holds it yet.
pub(crate) fn name(directory: &Path, spec: &Spec, name: &str) -> Result<(), String> {
    save(directory, spec)?;
    let entries = entries(directory)?;
    let entry = entries
        .iter()
        .find(|entry| entry.snapshot.as_ref().is_ok_and(|s| s.spec == *spec))
        .ok_or_else(|| format!("{}: the layout was not kept", directory.display()))?;
    rename(directory, entry, name)
}

/// An empty name removes it.
pub(crate) fn rename(directory: &Path, entry: &Entry, name: &str) -> Result<(), String> {
    update(directory, entry, |text| {
        with_metadata(text, "name", name.into(), name.is_empty())
    })
}

pub(crate) fn set_pinned(directory: &Path, entry: &Entry, pinned: bool) -> Result<(), String> {
    update(directory, entry, |text| {
        with_metadata(text, "pinned", pinned.into(), !pinned)
    })
}

fn update(
    directory: &Path,
    entry: &Entry,
    change: impl FnOnce(&str) -> io::Result<String>,
) -> Result<(), String> {
    let _lock = lock(directory).map_err(|error| at(directory, error))?;
    let text = fs::read_to_string(&entry.path).map_err(|error| at(&entry.path, error))?;
    let updated = change(&text).map_err(|error| at(&entry.path, error))?;
    if updated == text {
        return Ok(());
    }
    publish(&entry.path, &updated, |temporary| {
        fs::rename(temporary, &entry.path)
    })
    .map_err(|error| at(&entry.path, error))
}

/// `YYYYMMDDHHMMSS` as `YYYY-MM-DD_HH-MM-SS`, which still sorts by time and reads as one.
fn stamp(compact: &str) -> String {
    let c = compact;
    format!(
        "{}-{}-{}_{}-{}-{}",
        &c[0..4],
        &c[4..6],
        &c[6..8],
        &c[8..10],
        &c[10..12],
        &c[12..14]
    )
}

fn lock(directory: &Path) -> io::Result<fs::File> {
    fs::create_dir_all(directory)?;
    let lock = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(directory.join(".lock"))?;
    lock.lock()?;
    Ok(lock)
}

fn save_at(directory: &Path, stamp: &str, spec: &Spec) -> io::Result<()> {
    let _lock = lock(directory)?;
    let mut sequence = 0;
    for ((existing, index), path) in snapshots(directory)? {
        if existing == stamp {
            sequence = sequence.max(index);
        }
        let saved = fs::read_to_string(&path)?;
        if snapshot(&saved).is_ok_and(|saved| saved.spec == *spec) {
            return Ok(());
        }
    }
    let next = sequence
        .checked_add(1)
        .ok_or_else(|| io::Error::other("layout history sequence overflow"))?;
    let path = directory.join(format!("{stamp}_{next:03}.toml"));
    // A hard link fails instead of replacing a file that appeared meanwhile.
    publish(&path, &write(spec), |temporary| {
        fs::hard_link(temporary, &path)
    })
}

static TEMPORARY: AtomicU64 = AtomicU64::new(0);

/// Writes `text` whole to a temporary file beside `path`, then hands it to `place`.
pub(super) fn publish(
    path: &Path,
    text: &str,
    place: impl FnOnce(&Path) -> io::Result<()>,
) -> io::Result<()> {
    use std::io::Write;
    let temporary = path.with_file_name(format!(
        ".{}-{}.tmp",
        std::process::id(),
        TEMPORARY.fetch_add(1, Ordering::Relaxed)
    ));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(&temporary)?;
        file.write_all(text.as_bytes())?;
        file.sync_all()?;
        drop(file);
        place(&temporary)
    })();
    let _ = fs::remove_file(&temporary);
    result
}

/// Sets the top-level `key` to `value`, keeping the rest of the text as written. A missing key
/// stays missing when `omit_if_absent`.
fn with_metadata(
    text: &str,
    key: &str,
    value: toml::Value,
    omit_if_absent: bool,
) -> io::Result<String> {
    let fields: std::collections::BTreeMap<String, toml::Spanned<toml::Value>> =
        toml::from_str(text).map_err(io::Error::other)?;
    if let Some(old) = fields.get(key) {
        if std::mem::discriminant(old.get_ref()) != std::mem::discriminant(&value) {
            return Err(io::Error::new(
                ErrorKind::InvalidData,
                format!("{key} must be a {}", value.type_str()),
            ));
        }
        if old.get_ref() == &value {
            return Ok(text.into());
        }
        let mut updated = text.to_owned();
        updated.replace_range(old.span(), &value.to_string());
        Ok(updated)
    } else if omit_if_absent {
        Ok(text.into())
    } else {
        Ok(format!("{key} = {value}\n{text}"))
    }
}

type SnapshotPath = ((String, u32), PathBuf);

fn snapshots(directory: &Path) -> io::Result<Vec<SnapshotPath>> {
    let entries = match fs::read_dir(directory) {
        Ok(entries) => entries,
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(vec![]),
        Err(error) => return Err(error),
    };
    let mut paths = vec![];
    for entry in entries {
        let entry = entry?;
        let name = entry.file_name();
        let Some((stamp, index)) = name
            .to_str()
            .and_then(|name| name.strip_suffix(".toml"))
            .and_then(|name| name.rsplit_once('_'))
        else {
            continue;
        };
        let Ok(sequence) = index.parse() else {
            continue;
        };
        if stamp.len() == 19 && index == format!("{sequence:03}") && entry.file_type()?.is_file() {
            paths.push(((stamp.into(), sequence), entry.path()));
        }
    }
    Ok(paths)
}

fn at(path: &Path, error: io::Error) -> String {
    format!("{}: {error}", path.display())
}

#[cfg(test)]
mod tests;
