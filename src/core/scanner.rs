use std::collections::HashSet;
use std::env;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

pub(crate) struct ScanResult {
    pub(crate) files: Vec<PathBuf>,
    pub(crate) errors: Vec<ScanError>,
}

pub(crate) struct ScanError {
    pub(crate) path: PathBuf,
    pub(crate) error: io::Error,
}

pub(super) fn user_applications_dir() -> io::Result<PathBuf> {
    Ok(data_home()?.join("applications"))
}

fn application_dirs() -> io::Result<Vec<PathBuf>> {
    let mut paths = Vec::new();

    let path = data_home()?;
    paths.push(path);

    let data_dirs = match env::var_os("XDG_DATA_DIRS") {
        Some(value) if !value.is_empty() => env::split_paths(&value)
            .filter(|p| p.is_absolute())
            .collect::<Vec<_>>(),
        _ => vec![
            PathBuf::from("/usr/local/share"),
            PathBuf::from("/usr/share"),
        ],
    };

    paths.extend(data_dirs);

    for path in &mut paths {
        path.push("applications");
    }

    Ok(paths)
}

fn data_home() -> io::Result<PathBuf> {
    match env::var_os("XDG_DATA_HOME") {
        Some(value) if !value.is_empty() && PathBuf::from(&value).is_absolute() => {
            Ok(PathBuf::from(value))
        }
        _ => match env::var_os("HOME") {
            Some(home) if !home.is_empty() && PathBuf::from(&home).is_absolute() => {
                Ok(PathBuf::from(home).join(".local/share"))
            }
            _ => Err(io::Error::new(
                io::ErrorKind::NotFound,
                "HOME must be set to a non-empty absolute path",
            )),
        },
    }
}

fn existing_application_dirs() -> io::Result<Vec<PathBuf>> {
    let paths = application_dirs()?;
    let mut existing = Vec::new();

    for path in &paths {
        match fs::metadata(path) {
            Ok(metadata) if metadata.is_dir() => {
                existing.push(path.to_path_buf());
            }
            Ok(_) => {}
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }

    Ok(existing)
}

pub(crate) fn desktop_files() -> io::Result<ScanResult> {
    let mut files = Vec::new();
    let mut errors = Vec::new();
    let mut seen = HashSet::new();

    let paths = existing_application_dirs()?;

    for path in paths {
        let entries = match fs::read_dir(&path) {
            Ok(entries) => entries,
            Err(error) => {
                errors.push(ScanError {
                    path: path.clone(),
                    error,
                });
                continue;
            }
        };

        for entry in entries {
            match entry {
                Ok(entry) => {
                    let file_path = entry.path();

                    if file_path.is_file()
                        && file_path.extension().is_some_and(|ext| ext == "desktop")
                        && let Some(file_name) = file_path.file_name()
                        && seen.insert(file_name.to_os_string())
                    {
                        files.push(file_path);
                    }
                }

                Err(error) => {
                    errors.push(ScanError {
                        path: path.clone(),
                        error,
                    });
                }
            }
        }
    }

    Ok(ScanResult { files, errors })
}

pub(crate) fn read_desktop_file(path: &Path) -> io::Result<String> {
    fs::read_to_string(path)
}

pub(super) fn system_desktop_path(desktop_id: &str) -> io::Result<Option<PathBuf>> {
    let paths = application_dirs()?;
    let local_dir = user_applications_dir()?;

    for dir in paths {
        if dir != local_dir && dir.is_dir() {
            let desktop_path = dir.join(desktop_id);

            if desktop_path.exists() {
                return Ok(Some(desktop_path));
            }
        }
    }

    Ok(None)
}
