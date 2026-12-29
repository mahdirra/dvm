use crate::core::entry::{has_desktop_entry_group, set_no_display};
use crate::core::scanner::{system_desktop_path, user_applications_dir};
use std::fs::OpenOptions;
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) enum ManagerError {
    InvalidDesktopId,
    Io(std::io::Error),
}

impl std::fmt::Display for ManagerError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ManagerError::InvalidDesktopId => {
                write!(f, "invalid desktop ID")
            }
            ManagerError::Io(error) => {
                write!(f, "{}", error)
            }
        }
    }
}

impl std::error::Error for ManagerError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            ManagerError::InvalidDesktopId => None,
            ManagerError::Io(error) => Some(error),
        }
    }
}

impl From<std::io::Error> for ManagerError {
    fn from(error: std::io::Error) -> Self {
        ManagerError::Io(error)
    }
}

fn local_desktop_path(desktop_id: &str) -> Result<PathBuf, ManagerError> {
    if !is_valid_desktop_id(desktop_id) {
        return Err(ManagerError::InvalidDesktopId);
    }
    let path = user_applications_dir()?;
    Ok(path.join(desktop_id))
}

fn local_desktop_exists(desktop_id: &str) -> Result<bool, ManagerError> {
    let path = local_desktop_path(desktop_id)?;
    Ok(path.exists())
}

fn ensure_applications_dir() -> Result<(), ManagerError> {
    let path = user_applications_dir()?;
    std::fs::create_dir_all(&path)?;
    Ok(())
}

fn write_local_desktop(desktop_id: &str, content: &str) -> Result<(), ManagerError> {
    let path = local_desktop_path(desktop_id)?;
    OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&path)?
        .write_all(content.as_bytes())?;

    Ok(())
}

fn read_system_desktop(desktop_id: &str) -> Result<Option<String>, ManagerError> {
    let path = system_desktop_path(desktop_id)?;
    if let Some(path) = path {
        if !path.symlink_metadata()?.file_type().is_file() {
            return Err(
                std::io::Error::new(std::io::ErrorKind::InvalidData, "not a regular file").into(),
            );
        }
        let content = std::fs::read_to_string(path)?;
        if !has_desktop_entry_group(&content) {
            return Err(std::io::Error::new(
                std::io::ErrorKind::InvalidData,
                "missing [Desktop Entry] group",
            )
            .into());
        }
        Ok(Some(content))
    } else {
        Ok(None)
    }
}

pub(crate) fn hide_desktop(desktop_id: &str) -> Result<(), ManagerError> {
    if local_desktop_exists(desktop_id)? {
        return Err(std::io::Error::new(
            std::io::ErrorKind::AlreadyExists,
            "desktop entry already exists",
        )
        .into());
    }
    let content = match read_system_desktop(desktop_id)? {
        Some(content) => content,
        None => {
            return Err(std::io::Error::new(
                std::io::ErrorKind::NotFound,
                "desktop entry not found",
            )
            .into());
        }
    };
    let modified_content = set_no_display(&content);
    ensure_applications_dir()?;
    write_local_desktop(desktop_id, &modified_content)?;
    Ok(())
}

pub(crate) fn show_desktop(desktop_id: &str) -> Result<(), ManagerError> {
    let local_path = local_desktop_path(desktop_id)?;
    match std::fs::remove_file(&local_path) {
        Ok(()) => {}
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
        Err(error) => return Err(ManagerError::Io(error)),
    }
    Ok(())
}

fn is_valid_desktop_id(desktop_id: &str) -> bool {
    !desktop_id.is_empty()
        && desktop_id.ends_with(".desktop")
        && !desktop_id.contains("/")
        && !desktop_id.contains("\\")
        && desktop_id != "."
        && desktop_id != ".."
}
