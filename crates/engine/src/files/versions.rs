//! Fassungen in `.stversions`: ablegen, vor dem Ausdünnen bewahren, wiederfinden.

use std::path::{Path, PathBuf};

use super::tag::{go_ext, version_tag};
use super::{
    Offset, VERSIONS_DIR, file_within, format_tag, regular_file, safe_relative, split_path,
    tag_filename, taken,
};
use crate::error::{Error, Result, io_at};

/// Im Namen einer Fassung, die jemand bewusst verworfen hat ([`keep_discarded`]).
const KEPT_MARK: &str = ".stellwerk-kept-";

/// Moves a file into `.stversions` under Syncthing's name for a version made now. When a
/// version with that second exists (two resolves in one second), the next free second is
/// taken: `rename` would replace it.
pub fn archive(root: &Path, path: &str, now: i64, offset: &Offset) -> Result<String> {
    let source = root.join(safe_relative(path)?);
    let (target, archived) =
        version_target(root, now, |at| tag_filename(path, &format_tag(at, offset)))?;
    std::fs::rename(&source, &target).map_err(io_at(&source))?;
    Ok(archived)
}

/// Puts a copy of a file into `.stversions` like [`archive`], and leaves the file where it is.
/// Of a symbolic link, the link is kept, never what it points to.
pub fn keep_copy(root: &Path, path: &str, now: i64, offset: &Offset) -> Result<String> {
    let source = root.join(safe_relative(path)?);
    let (target, archived) =
        version_target(root, now, |at| tag_filename(path, &format_tag(at, offset)))?;
    place(&source, &target)?;
    Ok(archived)
}

/// Bewahrt die Datei unter `path`, die gleich bewusst verworfen wird, vor dem Ausdünnen. Die
/// gestaffelte Aufbewahrung löscht von den Versionen eines Namens jede, die der vorigen zu nah
/// ist, und behält die älteste bis zum Höchstalter (lib/versioner/staggered.go, `toRemove`). Mit
/// dem Zeitpunkt im Namen ist diese Fassung die einzige und damit die älteste ihres Namens.
/// [`kept_original`] ordnet sie wieder ihrer Datei zu.
pub fn keep_discarded(root: &Path, path: &str, now: i64, offset: &Offset) -> Result<()> {
    let source = root.join(safe_relative(path)?);
    if regular_file(&source).is_none() {
        // Links führt Syncthing nicht als Versionen (lib/versioner/util.go, `retrieveVersions`).
        return Ok(());
    }
    let (target, _) = version_target(root, now, |at| kept_file(path, &format_tag(at, offset)))?;
    place(&source, &target)
}

/// Der Name einer bewahrten Fassung in `.stversions`: `name.stellwerk-kept-TAG~TAG.ext`.
fn kept_file(path: &str, tag: &str) -> String {
    let (dir, file) = split_path(path);
    let (stem, ext) = go_ext(file);
    tag_filename(&format!("{dir}{stem}{KEPT_MARK}{tag}{ext}"), tag)
}

/// Die Datei, zu der eine bewahrte Fassung gehört, aus dem Pfad und der Zeit, mit denen Syncthing
/// sie aufführt; `None` für jede andere Version.
pub fn kept_original(listed: &str, version_time: &str) -> Option<String> {
    let mark = format!("{KEPT_MARK}{}", version_tag(version_time)?);
    let (dir, file) = split_path(listed);
    let (stem, ext) = file.rsplit_once(&mark)?;
    (ext.is_empty() || ext.starts_with('.')).then(|| format!("{dir}{stem}{ext}"))
}

/// Wo in `.stversions` die Fassung von `path` liegt, relativ dazu: unter Syncthings Namen, mit
/// der Zeit am Ende (`.env~TAG`, so legte Stellwerk bis 0.5.0 Dateien mit führendem Punkt ab, und
/// Syncthing führt sie auf), oder bewahrt ([`keep_discarded`]).
pub fn stored_version(root: &Path, path: &str, version_time: &str) -> Option<PathBuf> {
    let tag = version_tag(version_time)?;
    [
        tag_filename(path, &tag),
        format!("{path}~{tag}"),
        kept_file(path, &tag),
    ]
    .iter()
    .filter_map(|name| safe_relative(name).ok())
    .find(|name| file_within(&root.join(VERSIONS_DIR), name).is_some())
}

/// Sorgt dafür, dass Syncthing die Fassung zurücklegen kann: Es sucht sie nur unter seinem Namen
/// (lib/versioner/util.go, `restoreFile`). Liegt sie unter einem anderen, bekommt sie ihn dazu.
pub fn prepare_restore(root: &Path, path: &str, version_time: &str) -> Result<()> {
    let missing = || Error::Archive(format!("version not found: {path} from {version_time}"));
    let stored = stored_version(root, path, version_time).ok_or_else(missing)?;
    let tag = version_tag(version_time).ok_or_else(missing)?;
    let expected = safe_relative(&tag_filename(path, &tag))?;
    if stored == expected {
        return Ok(());
    }
    let versions = root.join(VERSIONS_DIR);
    place(&versions.join(stored), &versions.join(expected))
}

/// Where a version made at `now` goes, its directory created: the absolute path and the one
/// relative to the folder. `name` gives its name in `.stversions` for a second.
fn version_target(
    root: &Path,
    now: i64,
    name: impl Fn(i64) -> String,
) -> Result<(PathBuf, String)> {
    let versions = root.join(VERSIONS_DIR);
    let tagged = (now..)
        .map(name)
        .find(|tagged| !taken(&versions.join(tagged)))
        .expect("some second is free");
    let target = versions.join(&tagged);
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent).map_err(io_at(parent))?;
    }
    Ok((target, format!("{VERSIONS_DIR}/{tagged}")))
}

/// Legt `source` zusätzlich unter `target` ab: a hard link, which costs no space and keeps the
/// content when Syncthing replaces the file; a copy where the file system has no links.
fn place(source: &Path, target: &Path) -> Result<()> {
    let meta = std::fs::symlink_metadata(source).map_err(io_at(source))?;
    if meta.is_symlink() {
        return copy_link(source, target).map_err(io_at(source));
    }
    if std::fs::hard_link(source, target).is_ok() {
        return Ok(());
    }
    if let Err(err) = std::fs::copy(source, target) {
        // Eine halbe Kopie sähe später wie eine Fassung aus.
        let _ = std::fs::remove_file(target);
        return Err(io_at(source)(err));
    }
    // Wie Syncthing beim Ablegen (`archiveFile`); ohne die Zeit bleibt der Inhalt trotzdem.
    let _ = meta
        .modified()
        .and_then(|at| std::fs::File::open(target)?.set_modified(at));
    Ok(())
}

#[cfg(unix)]
fn copy_link(source: &Path, target: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(std::fs::read_link(source)?, target)
}

/// Syncthing überträgt unter Windows keine Links, also gibt es keinen, der zu sichern wäre.
#[cfg(not(unix))]
fn copy_link(_: &Path, _: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}

#[cfg(test)]
mod tests {
    use super::super::utc;
    use super::*;

    const AT: &str = "1970-01-01T00:00:00Z";

    fn folder_with(path: &str) -> tempfile::TempDir {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(file, "mine").unwrap();
        dir
    }

    /// Der Name, unter dem Syncthing eine Version aufführt, ohne `~TAG` (`UntagFilename`).
    fn listed(name: &str) -> String {
        name.replacen("~19700101-000000", "", 1)
    }

    #[test]
    fn a_kept_version_belongs_to_its_file() {
        for path in ["a/b/config.ts", "Makefile", ".env", "x/archive.tar.gz"] {
            let dir = folder_with(path);
            keep_discarded(dir.path(), path, 0, &utc).unwrap();
            let name = kept_file(path, "19700101-000000");
            assert_ne!(listed(&name), path, "a name of its own");
            assert_eq!(kept_original(&listed(&name), AT).as_deref(), Some(path));
            assert_eq!(kept_original(path, AT), None);
            assert_eq!(
                stored_version(dir.path(), path, AT),
                Some(PathBuf::from(&name))
            );

            prepare_restore(dir.path(), path, AT).unwrap();
            let expected = tag_filename(path, "19700101-000000");
            let versions = dir.path().join(VERSIONS_DIR);
            assert_eq!(
                std::fs::read_to_string(versions.join(expected)).unwrap(),
                "mine"
            );
            assert!(versions.join(name).exists(), "still safe from thinning");
        }
    }

    #[test]
    fn a_time_in_the_name_alone_makes_no_kept_version() {
        let other = "config.stellwerk-kept-20261221-103000.ts";
        assert_eq!(kept_original(other, AT), None, "another time");
        let longer = "config.stellwerk-kept-19700101-000000x.ts";
        assert_eq!(kept_original(longer, AT), None);
    }

    #[test]
    fn versions_with_the_time_at_the_end_are_found_and_made_restorable() {
        let dir = folder_with(".stversions/sub/.env~19700101-000000");
        let found = stored_version(dir.path(), "sub/.env", AT);
        assert_eq!(found, Some(PathBuf::from("sub/.env~19700101-000000")));
        prepare_restore(dir.path(), "sub/.env", AT).unwrap();
        assert!(
            dir.path()
                .join(".stversions/sub/~19700101-000000.env")
                .exists()
        );
        assert!(prepare_restore(dir.path(), "sub/other", AT).is_err());
        assert_eq!(stored_version(dir.path(), "../sub/.env", AT), None);
    }

    #[cfg(unix)]
    #[test]
    fn of_a_link_the_link_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        std::os::unix::fs::symlink("/etc/passwd", dir.path().join("link")).unwrap();
        let kept = keep_copy(dir.path(), "link", 0, &utc).unwrap();
        let target = std::fs::read_link(dir.path().join(kept)).unwrap();
        assert_eq!(target, Path::new("/etc/passwd"));
    }
}
