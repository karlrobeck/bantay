//! Repository root and configuration file discovery.

use std::path::{Component, Path, PathBuf};

use crate::features::config::{CONFIG_FILE_NAME, ConfigError, DiscoveredRoot};

/// Locates `bantay.toml` and the repository root starting from `start`.
///
/// Inside a Git worktree the search walks upward through the worktree root; outside Git only
/// `start` is checked. When no configuration file is found, the root is the Git worktree root or
/// `start`.
pub fn discover(start: &Path) -> Result<DiscoveredRoot, ConfigError> {
    if start.is_absolute() {
        return Ok(discover_in(start, Path::new("")));
    }
    let cwd = std::env::current_dir().map_err(|error| {
        ConfigError::global(format!("cannot determine current directory: {error}"))
    })?;
    Ok(discover_in(start, &cwd))
}

/// Locates `bantay.toml` and the repository root for `start` resolved against `cwd`.
///
/// Paths are normalized lexically (`cwd`/`.`/`..`); symlinks are not resolved.
pub fn discover_in(start: &Path, cwd: &Path) -> DiscoveredRoot {
    let start = normalize_absolute(start, cwd);
    let worktree_root = git_worktree_root(&start);
    let stop = worktree_root.as_deref().unwrap_or(&start);
    let mut current = Some(start.as_path());
    while let Some(directory) = current {
        let candidate = directory.join(CONFIG_FILE_NAME);
        if candidate.is_file() {
            return DiscoveredRoot {
                root: directory.to_path_buf(),
                config_path: Some(candidate),
            };
        }
        if directory == stop {
            break;
        }
        current = directory.parent();
    }
    DiscoveredRoot {
        root: worktree_root.unwrap_or(start),
        config_path: None,
    }
}

fn normalize_absolute(start: &Path, cwd: &Path) -> PathBuf {
    let joined = if start.is_absolute() {
        start.to_path_buf()
    } else {
        cwd.join(start)
    };
    let mut normalized = PathBuf::new();
    for component in joined.components() {
        match component {
            Component::Prefix(prefix) => normalized.push(prefix.as_os_str()),
            Component::RootDir => normalized.push(component.as_os_str()),
            Component::CurDir => {}
            Component::ParentDir => {
                let _ = normalized.pop();
            }
            Component::Normal(part) => normalized.push(part),
        }
    }
    normalized
}

fn git_worktree_root(start: &Path) -> Option<PathBuf> {
    let mut current = Some(start);
    while let Some(directory) = current {
        if directory.join(".git").exists() {
            return Some(directory.to_path_buf());
        }
        current = directory.parent();
    }
    None
}
