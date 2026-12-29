//! The base MS-DOS disk that comes with the program: a gzip of a ProDOS hard disk image. The user
//! works on a copy of it, made once in the data folder and never written over. No egui in here.

use apple2_config::{Settings, SlotCardSpec};
use flate2::read::GzDecoder;
use std::io::{self, Read};
use std::path::{Path, PathBuf};

/// The packed image built into the program.
pub const BASE: &[u8] = include_bytes!("../../../assets/msdos/msdos-base.hdv.gz");

/// Folder of the copy, inside the data folder.
const DIR: &str = "msdos";
/// Name of the copy.
const FILE: &str = "MS-DOS.hdv";
/// Block of a hard disk image.
const BLOCK: usize = 512;

/// Where the user's copy goes when the settings file in use is in `settings_dir`: the platform
/// data folder with the platform settings, else (`-conf`, tests) beside that settings file, as
/// the saved machines are. Always absolute: the path is written in the machine.
pub fn disk_path(settings_dir: &Path) -> PathBuf {
    use apple2_config::store::{config_dir, data_dir};
    place(settings_dir, config_dir().as_deref(), data_dir().as_deref())
}

fn place(settings_dir: &Path, config: Option<&Path>, data: Option<&Path>) -> PathBuf {
    let absolute = |p: &Path| {
        let p = if p.as_os_str().is_empty() {
            Path::new(".")
        } else {
            p
        };
        std::path::absolute(p).unwrap_or_else(|_| p.to_path_buf())
    };
    let here = absolute(settings_dir);
    let base = match (config, data) {
        (Some(c), Some(d)) if absolute(c) == here => d.to_path_buf(),
        _ => here,
    };
    base.join(DIR).join(FILE)
}

/// Makes the copy at `path` out of `packed`, atomically. A file already there is the user's and
/// stays as it is.
pub fn create_copy(path: &Path, packed: &[u8]) -> io::Result<()> {
    if path.is_file() {
        return Ok(());
    }
    let mut image = Vec::new();
    GzDecoder::new(packed).read_to_end(&mut image)?;
    if image.is_empty() || !image.len().is_multiple_of(BLOCK) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidData,
            format!("{} bytes", image.len()),
        ));
    }
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir)?;
    }
    match apple2_printer::pdf::write_atomic(path, &image, false) {
        // somebody else made it meanwhile
        Err(e) if e.kind() == io::ErrorKind::AlreadyExists && path.is_file() => Ok(()),
        done => done,
    }
}

/// Makes the copy again when `settings` has it as a hard disk and it is gone: deleting or renaming
/// the file is how the user starts over from the original disk. On failure the missing disk is
/// reported when the machine opens it, as any other.
pub fn restore(settings: &Settings, settings_dir: &Path) {
    let path = disk_path(settings_dir);
    let used = settings.slots.0.iter().any(|c| match c {
        SlotCardSpec::GenericHdd { images, .. } => {
            images.iter().any(|i| i.as_deref() == Some(&*path))
        }
        _ => false,
    });
    if used && !path.exists() {
        let _ = create_copy(&path, BASE);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dir(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("a2-msdos-{tag}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn names(dir: &Path) -> Vec<std::ffi::OsString> {
        std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().file_name())
            .collect()
    }

    /// Only what any base disk has to be: it unpacks to whole blocks.
    #[test]
    fn the_built_in_disk_makes_a_copy_of_whole_blocks() {
        let d = dir("make");
        let path = d.join(DIR).join(FILE);
        create_copy(&path, BASE).unwrap();
        let len = std::fs::metadata(&path).unwrap().len();
        assert!(len > 0 && len.is_multiple_of(512), "{len}");
        assert_eq!(
            names(&d.join(DIR)),
            [FILE],
            "no temporary file is left behind"
        );
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn a_copy_that_exists_is_never_written_over() {
        let d = dir("keep");
        let path = d.join(FILE);
        std::fs::write(&path, b"the user's files").unwrap();
        create_copy(&path, BASE).unwrap();
        create_copy(&path, b"not even a gzip").unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"the user's files");
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn what_cannot_be_made_is_an_error_and_leaves_nothing() {
        let d = dir("bad");
        let path = d.join(FILE);
        assert!(create_copy(&path, b"not even a gzip").is_err());
        assert!(names(&d).is_empty());
        // a file where the folder should be
        std::fs::write(d.join(DIR), b"").unwrap();
        assert!(create_copy(&d.join(DIR).join(FILE), BASE).is_err());
        // a folder where the file should be
        std::fs::create_dir(&path).unwrap();
        assert!(create_copy(&path, BASE).is_err());
        assert!(names(&path).is_empty());
        std::fs::remove_dir_all(d).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn a_folder_without_permission_is_an_error() {
        use std::os::unix::fs::PermissionsExt;
        let d = dir("denied");
        let mode = |m| std::fs::set_permissions(&d, std::fs::Permissions::from_mode(m)).unwrap();
        mode(0o500);
        // root writes anywhere: nothing to see then
        if std::fs::write(d.join("probe"), b"").is_err() {
            let e = create_copy(&d.join(DIR).join(FILE), BASE).unwrap_err();
            assert_eq!(e.kind(), io::ErrorKind::PermissionDenied);
        }
        mode(0o700);
        std::fs::remove_dir_all(d).unwrap();
    }

    #[test]
    fn the_copy_follows_the_settings_in_use() {
        let root = std::env::temp_dir();
        let (config, data) = (root.join("config"), root.join("data"));
        let at = |s: &Path| place(s, Some(&config), Some(&data));
        assert_eq!(at(&config), data.join(DIR).join(FILE));
        // -conf somewhere else
        let other = root.join("other");
        assert_eq!(at(&other), other.join(DIR).join(FILE));
        // -conf with a bare file name
        assert!(at(Path::new("")).is_absolute());
    }
}
