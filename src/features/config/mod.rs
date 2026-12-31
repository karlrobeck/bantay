//! Loading and validating the `bantay.toml` configuration file.

mod discovery;
mod error;
mod model;
mod parse;

#[cfg(test)]
mod tests;

use std::path::Path;

pub use discovery::discover;
pub use error::ConfigError;
pub use model::{
    AliasMapping, Config, Dialect, DiscoveredRoot, Level, LoadedConfig, RuleOverride,
    SchemaMapping, SourcePosition,
};
pub use parse::parse_config;

/// Name of the configuration file discovered at the repository root.
pub const CONFIG_FILE_NAME: &str = "bantay.toml";

/// Locates configuration and the repository root starting at `start`, then loads and validates
/// `bantay.toml` when present.
pub fn load_from(start: &Path) -> Result<LoadedConfig, ConfigError> {
    let discovered = discover(start)?;
    let Some(config_path) = discovered.config_path else {
        return Ok(LoadedConfig {
            root: discovered.root,
            config_path: None,
            config: Config::defaults(),
        });
    };
    let source = std::fs::read_to_string(&config_path).map_err(|error| {
        ConfigError::in_file(
            &config_path,
            format!("cannot read configuration file: {error}"),
        )
    })?;
    let config = parse_config(&source, &config_path)?;
    Ok(LoadedConfig {
        root: discovered.root,
        config_path: Some(config_path),
        config,
    })
}
