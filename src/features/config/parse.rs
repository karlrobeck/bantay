//! Parsing and validating `bantay.toml` into the typed configuration model.

use std::collections::{BTreeMap, HashSet};
use std::ops::Range;
use std::path::Path;

use toml_edit::{Document, Item, TableLike, Value};

use crate::features::config::{
    AliasMapping, Config, ConfigError, Dialect, Level, RuleOverride, SchemaMapping, SourcePosition,
};
use crate::features::path_pattern::{CaptureMode, PathPattern};
use crate::shared::language::LanguageId;
use crate::shared::span::{Position, Span};

struct Ctx<'a> {
    source: &'a str,
    path: &'a Path,
}

impl Ctx<'_> {
    fn error_span(&self, span: Option<Range<usize>>, message: impl Into<String>) -> ConfigError {
        match span {
            Some(range) => {
                ConfigError::at(self.path, position_at(self.source, range.start), message)
            }
            None => ConfigError::in_file(self.path, message),
        }
    }

    fn error_item(&self, item: &Item, message: impl Into<String>) -> ConfigError {
        self.error_span(item.span(), message)
    }

    fn error_value(&self, value: &Value, message: impl Into<String>) -> ConfigError {
        self.error_span(value.span(), message)
    }

    fn error_key(
        &self,
        table: &dyn TableLike,
        key: &str,
        fallback: Option<Range<usize>>,
        message: impl Into<String>,
    ) -> ConfigError {
        self.error_span(key_span(table, key, fallback), message)
    }

    fn pattern_span(&self, span: Option<&Range<usize>>) -> Span {
        let (start, end) = span.map_or((0, 0), |range| {
            (
                range.start.min(self.source.len()),
                range.end.min(self.source.len()),
            )
        });
        let start_position = position_at(self.source, start);
        let end_position = position_at(self.source, end);
        Span::new(
            Position::new(start, start_position.line(), start_position.column()),
            Position::new(end, end_position.line(), end_position.column()),
        )
    }
}

struct TableEntry<'a> {
    table: &'a dyn TableLike,
    span: Option<Range<usize>>,
}

/// Parses and validates TOML configuration source.
pub fn parse_config(source: &str, path: &Path) -> Result<Config, ConfigError> {
    let document = Document::parse(source.to_owned()).map_err(|error| {
        let position = error.span().map(|range| position_at(source, range.start));
        ConfigError {
            path: Some(path.to_path_buf()),
            position,
            message: error.message().to_owned(),
        }
    })?;
    let ctx = Ctx { source, path };
    build_config(&ctx, document.as_table())
}

fn build_config(ctx: &Ctx<'_>, root: &dyn TableLike) -> Result<Config, ConfigError> {
    let mut version = None;
    let mut rulebase = None;
    let mut languages = None;
    let mut include = None;
    let mut exclude = None;
    let mut rule_overrides = None;
    let mut schemas = None;
    let mut aliases = None;

    for (key, item) in root.iter() {
        match key {
            "version" => version = Some(parse_version(ctx, item)?),
            "rulebase" => rulebase = Some(parse_rulebase(ctx, item)?),
            "languages" => languages = Some(parse_languages(ctx, item)?),
            "include" => include = Some(parse_glob_list(ctx, "include", item)?),
            "exclude" => exclude = Some(parse_glob_list(ctx, "exclude", item)?),
            "rules" => rule_overrides = Some(parse_rules(ctx, item)?),
            "schemas" => schemas = Some(parse_schemas(ctx, item)?),
            "imports" => aliases = Some(parse_imports(ctx, item)?),
            other => {
                let message = format!("unknown key `{other}`");
                return Err(ctx.error_key(root, key, item.span(), message));
            }
        }
    }

    Ok(Config {
        version: version.unwrap_or_else(|| "0.1".to_owned()),
        rulebase: rulebase.unwrap_or_else(|| vec!["rules".to_owned()]),
        languages: languages.unwrap_or_else(|| LanguageId::ALL.to_vec()),
        include: include.unwrap_or_else(|| vec!["**".to_owned()]),
        exclude: exclude.unwrap_or_default(),
        rule_overrides: rule_overrides.unwrap_or_default(),
        schemas: schemas.unwrap_or_default(),
        aliases: aliases.unwrap_or_default(),
    })
}

fn parse_version(ctx: &Ctx<'_>, item: &Item) -> Result<String, ConfigError> {
    let value = expect_string(ctx, "version", item)?;
    if value != "0.1" {
        let message = format!("unsupported configuration version `{value}`; expected \"0.1\"");
        return Err(ctx.error_item(item, message));
    }
    Ok(value.to_owned())
}

fn parse_rulebase(ctx: &Ctx<'_>, item: &Item) -> Result<Vec<String>, ConfigError> {
    let entries = string_array(ctx, "rulebase", item)?;
    let mut paths = Vec::with_capacity(entries.len());
    for (text, span) in entries {
        if let Err(reason) = validate_canonical_relative(text, true) {
            let message = format!("invalid rulebase path `{text}`: {reason}");
            return Err(ctx.error_span(span, message));
        }
        paths.push(text.to_owned());
    }
    Ok(paths)
}

fn parse_languages(ctx: &Ctx<'_>, item: &Item) -> Result<Vec<LanguageId>, ConfigError> {
    let entries = string_array(ctx, "languages", item)?;
    let mut languages = Vec::new();
    for (text, span) in entries {
        let Some(language) = LanguageId::parse(text) else {
            let message = format!("unknown language `{text}`");
            return Err(ctx.error_span(span, message));
        };
        if !languages.contains(&language) {
            languages.push(language);
        }
    }
    Ok(languages)
}

fn parse_glob_list(ctx: &Ctx<'_>, label: &str, item: &Item) -> Result<Vec<String>, ConfigError> {
    let entries = string_array(ctx, label, item)?;
    let mut globs = Vec::with_capacity(entries.len());
    for (text, span) in entries {
        let pattern_span = ctx.pattern_span(span.as_ref());
        if let Err(error) = PathPattern::compile(text, pattern_span, CaptureMode::Forbid) {
            let message = format!("invalid glob `{text}`: {error}");
            return Err(ctx.error_span(span, message));
        }
        globs.push(text.to_owned());
    }
    Ok(globs)
}

fn parse_rules(ctx: &Ctx<'_>, item: &Item) -> Result<BTreeMap<String, RuleOverride>, ConfigError> {
    let rules = expect_table_like(ctx, "rules", item)?;
    let mut overrides = BTreeMap::new();
    for (rule_id, rule_item) in rules.iter() {
        let Some(rule_table) = rule_item.as_table_like() else {
            let message = format!(
                "expected table for `rules.{rule_id}`, found {}",
                rule_item.type_name()
            );
            return Err(ctx.error_item(rule_item, message));
        };
        let mut level = None;
        for (key, value_item) in rule_table.iter() {
            match key {
                "level" => {
                    let label = format!("rules.{rule_id}.level");
                    let text = expect_string(ctx, &label, value_item)?;
                    let Some(parsed) = Level::parse(text) else {
                        let message = format!(
                            "invalid level `{text}`; expected error, warn, info, hint, or off"
                        );
                        return Err(ctx.error_item(value_item, message));
                    };
                    level = Some(parsed);
                }
                other => {
                    let message = format!("unknown key `{other}` in `[rules.{rule_id}]`");
                    return Err(ctx.error_key(rule_table, key, value_item.span(), message));
                }
            }
        }
        let Some(level) = level else {
            let message = format!("missing required key `level` in `[rules.{rule_id}]`");
            let location_span = rules
                .get_key_value(rule_id)
                .and_then(|(key, _)| key.span())
                .or_else(|| rule_item.span());
            return Err(ctx.error_span(location_span, message));
        };
        let location = rules
            .get_key_value(rule_id)
            .and_then(|(key, _)| key.span())
            .map(|span| position_at(ctx.source, span.start));
        overrides.insert(rule_id.to_owned(), RuleOverride { level, location });
    }
    Ok(overrides)
}

fn parse_schemas(ctx: &Ctx<'_>, item: &Item) -> Result<Vec<SchemaMapping>, ConfigError> {
    let entries = table_entries(ctx, "schemas", item)?;
    let mut schemas = Vec::with_capacity(entries.len());
    for (index, entry) in entries.into_iter().enumerate() {
        let mut include = None;
        let mut file = None;
        let mut dialect = None;
        let mut level = Level::Error;
        for (key, value_item) in entry.table.iter() {
            match key {
                "include" => {
                    let label = format!("schemas[{index}].include");
                    include = Some(parse_glob_list(ctx, &label, value_item)?);
                }
                "file" => {
                    let label = format!("schemas[{index}].file");
                    let text = expect_string(ctx, &label, value_item)?;
                    if let Err(reason) = validate_canonical_relative(text, false) {
                        let message = format!("invalid schema file path `{text}`: {reason}");
                        return Err(ctx.error_item(value_item, message));
                    }
                    file = Some(text.to_owned());
                }
                "dialect" => {
                    let label = format!("schemas[{index}].dialect");
                    let text = expect_string(ctx, &label, value_item)?;
                    let Some(parsed) = Dialect::parse(text) else {
                        let message = format!(
                            "invalid dialect `{text}`; expected \"2020-12\", \"draft-07\", or \"draft-04\""
                        );
                        return Err(ctx.error_item(value_item, message));
                    };
                    dialect = Some(parsed);
                }
                "level" => {
                    let label = format!("schemas[{index}].level");
                    let text = expect_string(ctx, &label, value_item)?;
                    let parsed = Level::parse(text).filter(|level| *level != Level::Off);
                    let Some(parsed) = parsed else {
                        let message =
                            format!("invalid level `{text}`; expected error, warn, info, or hint");
                        return Err(ctx.error_item(value_item, message));
                    };
                    level = parsed;
                }
                other => {
                    let message = format!("unknown key `{other}` in `[[schemas]]`");
                    return Err(ctx.error_key(entry.table, key, value_item.span(), message));
                }
            }
        }
        let Some(include) = include else {
            return Err(ctx.error_span(
                entry.span,
                "missing required key `include` in `[[schemas]]`",
            ));
        };
        let Some(file) = file else {
            return Err(ctx.error_span(entry.span, "missing required key `file` in `[[schemas]]`"));
        };
        schemas.push(SchemaMapping {
            include,
            file,
            dialect,
            level,
        });
    }
    Ok(schemas)
}

fn parse_imports(ctx: &Ctx<'_>, item: &Item) -> Result<Vec<AliasMapping>, ConfigError> {
    let imports = expect_table_like(ctx, "imports", item)?;
    let mut aliases = Vec::new();
    for (key, aliases_item) in imports.iter() {
        match key {
            "aliases" => {
                let entries = table_entries(ctx, "imports.aliases", aliases_item)?;
                let mut seen = HashSet::new();
                for (index, entry) in entries.into_iter().enumerate() {
                    let label = format!("imports.aliases[{index}]");
                    let mut prefix = None;
                    let mut target = None;
                    for (entry_key, value_item) in entry.table.iter() {
                        match entry_key {
                            "prefix" => {
                                let value_label = format!("{label}.prefix");
                                let text = expect_string(ctx, &value_label, value_item)?;
                                if let Err(reason) = validate_alias_prefix(text) {
                                    let message =
                                        format!("invalid import alias prefix `{text}`: {reason}");
                                    return Err(ctx.error_item(value_item, message));
                                }
                                if !seen.insert(text.to_owned()) {
                                    let message = format!("duplicate import alias prefix `{text}`");
                                    return Err(ctx.error_item(value_item, message));
                                }
                                prefix = Some(text.to_owned());
                            }
                            "target" => {
                                let value_label = format!("{label}.target");
                                let text = expect_string(ctx, &value_label, value_item)?;
                                if let Err(reason) = validate_alias_target(text) {
                                    let message =
                                        format!("invalid import alias target `{text}`: {reason}");
                                    return Err(ctx.error_item(value_item, message));
                                }
                                target = Some(text.to_owned());
                            }
                            other => {
                                let message = format!("unknown key `{other}` in `{label}`");
                                return Err(ctx.error_key(
                                    entry.table,
                                    entry_key,
                                    value_item.span(),
                                    message,
                                ));
                            }
                        }
                    }
                    let Some(prefix) = prefix else {
                        let message = format!("missing required key `prefix` in `{label}`");
                        return Err(ctx.error_span(entry.span, message));
                    };
                    let Some(target) = target else {
                        let message = format!("missing required key `target` in `{label}`");
                        return Err(ctx.error_span(entry.span, message));
                    };
                    aliases.push(AliasMapping { prefix, target });
                }
            }
            other => {
                let message = format!("unknown key `{other}` in `imports`");
                return Err(ctx.error_key(imports, key, aliases_item.span(), message));
            }
        }
    }
    Ok(aliases)
}

fn expect_string<'a>(ctx: &Ctx<'_>, label: &str, item: &'a Item) -> Result<&'a str, ConfigError> {
    item.as_str().ok_or_else(|| {
        ctx.error_item(
            item,
            format!("expected string for `{label}`, found {}", item.type_name()),
        )
    })
}

fn expect_table_like<'a>(
    ctx: &Ctx<'_>,
    label: &str,
    item: &'a Item,
) -> Result<&'a dyn TableLike, ConfigError> {
    item.as_table_like().ok_or_else(|| {
        ctx.error_item(
            item,
            format!("expected table for `{label}`, found {}", item.type_name()),
        )
    })
}

type StringEntry<'a> = (&'a str, Option<Range<usize>>);

fn string_array<'a>(
    ctx: &Ctx<'_>,
    label: &str,
    item: &'a Item,
) -> Result<Vec<StringEntry<'a>>, ConfigError> {
    let Some(value) = item.as_value() else {
        return Err(ctx.error_item(
            item,
            format!("expected array for `{label}`, found {}", item.type_name()),
        ));
    };
    let Some(array) = value.as_array() else {
        return Err(ctx.error_value(
            value,
            format!("expected array for `{label}`, found {}", value.type_name()),
        ));
    };
    let mut entries = Vec::with_capacity(array.len());
    for (index, element) in array.iter().enumerate() {
        let Some(text) = element.as_str() else {
            let message = format!(
                "expected string at `{label}[{index}]`, found {}",
                element.type_name()
            );
            return Err(ctx.error_value(element, message));
        };
        entries.push((text, element.span()));
    }
    Ok(entries)
}

fn table_entries<'a>(
    ctx: &Ctx<'_>,
    label: &str,
    item: &'a Item,
) -> Result<Vec<TableEntry<'a>>, ConfigError> {
    if let Some(tables) = item.as_array_of_tables() {
        return Ok(tables
            .iter()
            .map(|table| TableEntry {
                table,
                span: table.span(),
            })
            .collect());
    }
    if let Some(value) = item.as_value() {
        if let Some(array) = value.as_array() {
            let mut entries = Vec::with_capacity(array.len());
            for (index, element) in array.iter().enumerate() {
                let Some(inline) = element.as_inline_table() else {
                    let message = format!(
                        "expected table at `{label}[{index}]`, found {}",
                        element.type_name()
                    );
                    return Err(ctx.error_value(element, message));
                };
                entries.push(TableEntry {
                    table: inline,
                    span: element.span(),
                });
            }
            return Ok(entries);
        }
    }
    Err(ctx.error_item(
        item,
        format!(
            "expected array of tables for `{label}`, found {}",
            item.type_name()
        ),
    ))
}

fn key_span(
    table: &dyn TableLike,
    key: &str,
    fallback: Option<Range<usize>>,
) -> Option<Range<usize>> {
    table
        .get_key_value(key)
        .and_then(|(key, _)| key.span())
        .or(fallback)
}

fn validate_canonical_relative(value: &str, allow_dot_root: bool) -> Result<(), &'static str> {
    if value.is_empty() {
        return Err("path cannot be empty");
    }
    if allow_dot_root && value == "." {
        return Ok(());
    }
    if value.contains('\0') {
        return Err("path cannot contain NUL");
    }
    if value.contains('\\') {
        return Err("path cannot contain a backslash");
    }
    let bytes = value.as_bytes();
    if bytes.len() >= 2 && bytes[0].is_ascii_alphabetic() && bytes[1] == b':' {
        return Err("path cannot start with a Windows drive prefix");
    }
    if value.contains("://") {
        return Err("path cannot be a URL");
    }
    if value.starts_with('/') {
        return Err("path cannot start with `/`");
    }
    if value.ends_with('/') {
        return Err("path cannot end with `/`");
    }
    for segment in value.split('/') {
        match segment {
            "" => return Err("path cannot contain an empty segment"),
            "." => return Err("path cannot contain a `.` segment"),
            ".." => return Err("path cannot contain a `..` segment"),
            _ => {}
        }
    }
    Ok(())
}

fn validate_alias_prefix(prefix: &str) -> Result<(), &'static str> {
    if prefix.is_empty() {
        return Err("prefix cannot be empty");
    }
    if prefix.contains('\0') {
        return Err("prefix cannot contain NUL");
    }
    if prefix.contains('\\') {
        return Err("prefix cannot contain a backslash");
    }
    if prefix.starts_with('/') {
        return Err("prefix cannot start with `/`");
    }
    if prefix.starts_with("./") || prefix.starts_with("../") {
        return Err("prefix cannot start with `./` or `../`");
    }
    Ok(())
}

fn validate_alias_target(target: &str) -> Result<(), &'static str> {
    validate_canonical_relative(target, false)?;
    if target.chars().any(|ch| matches!(ch, '*' | '?' | '{' | '}')) {
        return Err("target cannot contain path-pattern metacharacters");
    }
    Ok(())
}

fn position_at(source: &str, byte: usize) -> SourcePosition {
    let mut offset = byte.min(source.len());
    while offset > 0 && !source.is_char_boundary(offset) {
        offset -= 1;
    }
    let prefix = &source[..offset];
    let line = prefix.bytes().filter(|byte| *byte == b'\n').count() + 1;
    let line_start = prefix.rfind('\n').map_or(0, |index| index + 1);
    let column = source[line_start..offset].chars().count() + 1;
    SourcePosition::new(line, column)
}
