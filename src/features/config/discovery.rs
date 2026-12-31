//! Repository root and configuration file discovery.

use std::path::{Path, PathBuf};

use crate::features::config::{CONFIG_FILE_NAME, ConfigError, DiscoveredRoot};

/// Locates `bantay.toml` and the repository root starting from `start`.
///
/// Inside a Git worktree the search walks upward through the worktree root; outside Git only
/// `start` is checked. When no configuration file is found, the root is the Git worktree root or
/// `start`.
pub fn discover(start: &Path) -> Result<DiscoveredRoot, ConfigError> {
    let start = absolute_path(start)?;
    let worktree_root = git_worktree_root(&start);
    let stop = worktree_root.as_deref().unwrap_or(&start);
    let mut current = Some(start.as_path());
    while let Some(directory) = current {
        let candidate = directory.join(CONFIG_FILE_NAME);
        if candidate.is_file() {
            return Ok(DiscoveredRoot {
                root: directory.to_path_buf(),
                config_path: Some(candidate),
            });
        }
        if directory == stop {
            break;
        }
        current = directory.parent();
    }
    Ok(DiscoveredRoot {
        root: worktree_root.unwrap_or(start),
        config_path: None,
    })
}

fn absolute_path(path: &Path) -> Result<PathBuf, ConfigError> {
    if path.is_absolute() {
        return Ok(path.to_path_buf());
    }
    std::env::current_dir()
        .map(|cwd| cwd.join(path))
        .map_err(|error| {
            ConfigError::global(format!("cannot determine current directory: {error}"))
        })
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
