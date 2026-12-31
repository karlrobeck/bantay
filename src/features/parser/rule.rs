use crate::features::parser::ast::{
    Condition, ConditionKind, DependencyClauseKind, DependencyItem, Field, Ident, LayoutItem,
    MetaEntry, NamedArg, NumberLiteral, Pattern, PatternKind, RegexLiteral, RewriteTarget,
    RuleBody, RuleFile, SelectorLiteral, SnippetLiteral, Value, ValueKind,
};
use crate::features::parser::cursor::Cursor;
use crate::features::parser::error::ParseError;
use crate::features::tokenizer::token::{LexMode, TokenKind};
use crate::features::tokenizer::tokenize;
use crate::shared::span::Span;

/// Tokenizes and parses a `.bantay` rule file.
pub fn parse_rule_file(source: &str) -> Result<RuleFile, ParseError> {
    let tokens = tokenize(source, LexMode::Rule)?;
    let mut cursor = Cursor::new(&tokens);
    let file = parse_rule(&mut cursor)?;
    if !cursor.at_eof() {
        return Err(cursor.error("end of file"));
    }
    Ok(file)
}

fn is_meta_key(word: &str) -> bool {
    matches!(
        word,
        "title" | "description" | "level" | "languages" | "tags" | "profile" | "resolve_refs"
    )
}

fn parse_rule(cursor: &mut Cursor<'_>) -> Result<RuleFile, ParseError> {
    let start = cursor.expect_word("rule", "`rule` declaration")?;
    let rule_id = cursor.expect_ident("rule identifier")?;
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    let mut metadata = Vec::new();
    loop {
        let is_key = matches!(
            &cursor.peek().kind,
            TokenKind::Ident(word) if is_meta_key(word)
        );
        if !is_key {
            break;
        }
        metadata.push(parse_meta_entry(cursor)?);
        cursor.expect(&TokenKind::Comma, "`,`")?;
    }
    let body = parse_rule_body(cursor)?;
    cursor.eat(&TokenKind::Comma);
    let end = cursor.expect(&TokenKind::RBrace, "`}`")?;
    Ok(RuleFile {
        rule_id,
        metadata,
        body,
        span: Span::new(start.start, end.end),
    })
}

fn parse_meta_entry(cursor: &mut Cursor<'_>) -> Result<MetaEntry, ParseError> {
    let word = match &cursor.peek().kind {
        TokenKind::Ident(word) => word.clone(),
        _ => return Err(cursor.error("metadata key")),
    };
    cursor.bump();
    cursor.expect(&TokenKind::Eq, "`=`")?;
    match word.as_str() {
        "title" => Ok(MetaEntry::Title(cursor.expect_string("string")?)),
        "description" => Ok(MetaEntry::Description(cursor.expect_string("string")?)),
        "level" => Ok(MetaEntry::Level(cursor.expect_string("string")?)),
        "languages" => Ok(MetaEntry::Languages(parse_languages(cursor)?)),
        "tags" => Ok(MetaEntry::Tags(parse_tags(cursor)?)),
        "profile" => Ok(MetaEntry::Profile(
            cursor.expect_ident("profile identifier")?,
        )),
        "resolve_refs" => Ok(MetaEntry::ResolveRefs(cursor.expect_bool("boolean")?)),
        _ => Err(cursor.error("metadata key")),
    }
}

fn parse_languages(cursor: &mut Cursor<'_>) -> Result<Vec<Ident>, ParseError> {
    cursor.expect(&TokenKind::LBracket, "`[`")?;
    let mut items = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBracket) {
            break;
        }
        items.push(cursor.expect_ident("language identifier")?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    cursor.expect(&TokenKind::RBracket, "`]`")?;
    Ok(items)
}

fn parse_tags(
    cursor: &mut Cursor<'_>,
) -> Result<Vec<crate::features::parser::ast::StringLiteral>, ParseError> {
    cursor.expect(&TokenKind::LBracket, "`[`")?;
    let mut items = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBracket) {
            break;
        }
        items.push(cursor.expect_string("string")?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    cursor.expect(&TokenKind::RBracket, "`]`")?;
    Ok(items)
}

fn parse_rule_body(cursor: &mut Cursor<'_>) -> Result<RuleBody, ParseError> {
    if cursor.eat_word("pattern") {
        Ok(RuleBody::Pattern(parse_pattern(cursor)?))
    } else if cursor.eat_word("files") {
        let selector = cursor.expect_path_pattern("path pattern")?;
        cursor.expect_word("where", "`where`")?;
        cursor.expect(&TokenKind::LBrace, "`{`")?;
        let conditions = parse_conditions(cursor)?;
        cursor.expect(&TokenKind::RBrace, "`}`")?;
        Ok(RuleBody::Files {
            selector,
            conditions,
        })
    } else if cursor.eat_word("layout") {
        parse_layout_body(cursor)
    } else if cursor.eat_word("dependencies") {
        parse_dependencies_body(cursor)
    } else if matches!(cursor.peek().kind, TokenKind::Ident(_)) {
        Err(cursor.error("metadata key or rule body"))
    } else {
        Err(cursor.error("rule body"))
    }
}

fn parse_layout_body(cursor: &mut Cursor<'_>) -> Result<RuleBody, ParseError> {
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    if cursor.at(&TokenKind::RBrace) {
        return Err(cursor.error("`require` item"));
    }
    let mut items = Vec::new();
    loop {
        let start = cursor.expect_word("require", "`require` item")?;
        let require = cursor.expect_path_pattern("path pattern")?;
        let message = if cursor.at_word("message") {
            cursor.bump();
            cursor.expect(&TokenKind::Eq, "`=`")?;
            Some(cursor.expect_string("string")?)
        } else {
            None
        };
        let end = message.as_ref().map_or(require.span, |item| item.span);
        items.push(LayoutItem {
            require,
            message,
            span: Span::new(start.start, end.end),
        });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
        if cursor.at(&TokenKind::RBrace) {
            break;
        }
    }
    cursor.expect(&TokenKind::RBrace, "`}`")?;
    Ok(RuleBody::Layout(items))
}

fn parse_dependencies_body(cursor: &mut Cursor<'_>) -> Result<RuleBody, ParseError> {
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    if cursor.at(&TokenKind::RBrace) {
        return Err(cursor.error("`forbid` or `allow` clause"));
    }
    let mut items = Vec::new();
    loop {
        let start = cursor.peek().span;
        let kind = if cursor.eat_word("forbid") {
            DependencyClauseKind::Forbid
        } else if cursor.eat_word("allow") {
            DependencyClauseKind::Allow
        } else {
            return Err(cursor.error("`forbid` or `allow` clause"));
        };
        cursor.expect_word("from", "`from`")?;
        let from = cursor.expect_path_pattern("path pattern")?;
        cursor.expect_word("to", "`to`")?;
        let to = cursor.expect_path_pattern("path pattern")?;
        let message = if kind == DependencyClauseKind::Forbid && cursor.at_word("message") {
            cursor.bump();
            cursor.expect(&TokenKind::Eq, "`=`")?;
            Some(cursor.expect_string("string")?)
        } else {
            None
        };
        let end = message.as_ref().map_or(to.span, |item| item.span);
        items.push(DependencyItem {
            kind,
            from,
            to,
            message,
            span: Span::new(start.start, end.end),
        });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
        if cursor.at(&TokenKind::RBrace) {
            break;
        }
    }
    cursor.expect(&TokenKind::RBrace, "`}`")?;
    Ok(RuleBody::Dependencies(items))
}

fn parse_pattern(cursor: &mut Cursor<'_>) -> Result<Pattern, ParseError> {
    let pattern = parse_postfix(cursor)?;
    if cursor.at(&TokenKind::FatArrow) {
        cursor.bump();
        let replacement = parse_rewrite_target(cursor)?;
        let span = pattern.span.join(replacement.span());
        return Ok(Pattern {
            span,
            kind: PatternKind::Rewrite {
                pattern: Box::new(pattern),
                replacement,
            },
        });
    }
    Ok(pattern)
}

fn parse_rewrite_target(cursor: &mut Cursor<'_>) -> Result<RewriteTarget, ParseError> {
    if matches!(
        cursor.peek().kind,
        TokenKind::Snippet(_) | TokenKind::LanguageSnippet { .. }
    ) {
        Ok(RewriteTarget::Snippet(parse_snippet_literal(cursor)?))
    } else if matches!(cursor.peek().kind, TokenKind::Metavar(_)) {
        Ok(RewriteTarget::Metavar(
            cursor.expect_metavar("metavariable")?,
        ))
    } else if cursor.at(&TokenKind::Dot) {
        Ok(RewriteTarget::Delete(cursor.bump().span))
    } else {
        Err(cursor.error("rewrite replacement"))
    }
}

fn parse_snippet_literal(cursor: &mut Cursor<'_>) -> Result<SnippetLiteral, ParseError> {
    let (language, text) = match &cursor.peek().kind {
        TokenKind::Snippet(text) => (None, text.clone()),
        TokenKind::LanguageSnippet { language, text } => (Some(*language), text.clone()),
        _ => return Err(cursor.error("snippet")),
    };
    let span = cursor.bump().span;
    Ok(SnippetLiteral {
        language,
        text,
        span,
    })
}

fn parse_postfix(cursor: &mut Cursor<'_>) -> Result<Pattern, ParseError> {
    let mut pattern = parse_primary(cursor)?;
    loop {
        if cursor.at_word("as") {
            cursor.bump();
            let name = cursor.expect_metavar("metavariable")?;
            let span = pattern.span.join(name.span);
            pattern = Pattern {
                span,
                kind: PatternKind::As {
                    pattern: Box::new(pattern),
                    name,
                },
            };
        } else if cursor.at_word("where") {
            cursor.bump();
            cursor.expect(&TokenKind::LBrace, "`{`")?;
            let conditions = parse_conditions(cursor)?;
            let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
            let span = pattern.span.join(closing);
            pattern = Pattern {
                span,
                kind: PatternKind::Where {
                    pattern: Box::new(pattern),
                    conditions,
                },
            };
        } else if cursor.at_word("limit") {
            cursor.bump();
            let limit = cursor.expect_integer("integer limit")?;
            let span = pattern.span.join(limit.span);
            pattern = Pattern {
                span,
                kind: PatternKind::Limit {
                    pattern: Box::new(pattern),
                    limit,
                },
            };
        } else {
            break;
        }
    }
    Ok(pattern)
}

fn parse_primary(cursor: &mut Cursor<'_>) -> Result<Pattern, ParseError> {
    let start = cursor.peek().span;
    if let TokenKind::Ident(word) = &cursor.peek().kind {
        let word = word.clone();
        return parse_word_primary(cursor, &word, start);
    }
    if let Some(pattern) = parse_snippet_or_selector_primary(cursor)? {
        return Ok(pattern);
    }
    if matches!(cursor.peek().kind, TokenKind::Regex(_)) {
        return parse_regex_primary(cursor);
    }
    if matches!(cursor.peek().kind, TokenKind::String(_)) {
        let literal = cursor.expect_string("string")?;
        let span = literal.span;
        return Ok(Pattern {
            span,
            kind: PatternKind::String(literal),
        });
    }
    if matches!(cursor.peek().kind, TokenKind::Number(_)) {
        let number = cursor.expect_number("number")?;
        let span = number.span;
        return Ok(Pattern {
            span,
            kind: PatternKind::Number(number),
        });
    }
    if cursor.at(&TokenKind::Minus) {
        let minus = cursor.bump().span;
        let number = cursor.expect_number("number after `-`")?;
        let span = minus.join(number.span);
        let literal = NumberLiteral::new(true, number.text, span);
        return Ok(Pattern {
            span,
            kind: PatternKind::Number(literal),
        });
    }
    if matches!(cursor.peek().kind, TokenKind::Metavar(_)) {
        let name = cursor.expect_metavar("metavariable")?;
        let span = name.span;
        return Ok(Pattern {
            span,
            kind: PatternKind::Metavar(name),
        });
    }
    if cursor.at(&TokenKind::AnonMetavar) {
        let span = cursor.bump().span;
        return Ok(Pattern {
            span,
            kind: PatternKind::AnonMetavar,
        });
    }
    if cursor.at(&TokenKind::SpreadMetavar) {
        let span = cursor.bump().span;
        return Ok(Pattern {
            span,
            kind: PatternKind::SpreadMetavar,
        });
    }
    if cursor.at(&TokenKind::Dot) {
        let span = cursor.bump().span;
        return Ok(Pattern {
            span,
            kind: PatternKind::Dot,
        });
    }
    if cursor.at(&TokenKind::LBracket) || cursor.at(&TokenKind::LParen) {
        return parse_group_or_list_primary(cursor);
    }
    Err(cursor.error("pattern"))
}

fn parse_snippet_or_selector_primary(
    cursor: &mut Cursor<'_>,
) -> Result<Option<Pattern>, ParseError> {
    if matches!(
        cursor.peek().kind,
        TokenKind::Snippet(_) | TokenKind::LanguageSnippet { .. }
    ) {
        let literal = parse_snippet_literal(cursor)?;
        let span = literal.span;
        return Ok(Some(Pattern {
            span,
            kind: PatternKind::Snippet(literal),
        }));
    }
    if matches!(cursor.peek().kind, TokenKind::PathPattern(_)) {
        let literal = cursor.expect_path_pattern("path pattern")?;
        let span = literal.span;
        return Ok(Some(Pattern {
            span,
            kind: PatternKind::PathPattern(literal),
        }));
    }
    if let TokenKind::JsonPath(text) = &cursor.peek().kind {
        let text = text.clone();
        let span = cursor.bump().span;
        return Ok(Some(Pattern {
            span,
            kind: PatternKind::JsonPath(SelectorLiteral { text, span }),
        }));
    }
    if let TokenKind::XPath(text) = &cursor.peek().kind {
        let text = text.clone();
        let span = cursor.bump().span;
        return Ok(Some(Pattern {
            span,
            kind: PatternKind::XPath(SelectorLiteral { text, span }),
        }));
    }
    Ok(None)
}

fn parse_regex_primary(cursor: &mut Cursor<'_>) -> Result<Pattern, ParseError> {
    let text = match &cursor.peek().kind {
        TokenKind::Regex(text) => text.clone(),
        _ => return Err(cursor.error("regex")),
    };
    let span = cursor.bump().span;
    let literal = RegexLiteral { text, span };
    let mut captures = Vec::new();
    if cursor.at(&TokenKind::LParen) {
        cursor.bump();
        if !cursor.at(&TokenKind::RParen) {
            loop {
                captures.push(cursor.expect_metavar("capture metavariable")?);
                if !cursor.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        cursor.expect(&TokenKind::RParen, "`)`")?;
    }
    let full = span.join(cursor.previous_span());
    Ok(Pattern {
        span: full,
        kind: PatternKind::Regex { literal, captures },
    })
}

fn parse_group_or_list_primary(cursor: &mut Cursor<'_>) -> Result<Pattern, ParseError> {
    let open_token = cursor.bump();
    let open = open_token.span;
    if open_token.kind == TokenKind::LParen {
        let mut inner = parse_pattern(cursor)?;
        let closing = cursor.expect(&TokenKind::RParen, "`)`")?;
        inner.span = open.join(closing);
        return Ok(inner);
    }
    let mut items = Vec::new();
    loop {
        if cursor.at(&TokenKind::RBracket) {
            break;
        }
        items.push(parse_pattern(cursor)?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RBracket, "`]`")?;
    Ok(Pattern {
        span: open.join(closing),
        kind: PatternKind::List(items),
    })
}

fn parse_word_primary(
    cursor: &mut Cursor<'_>,
    word: &str,
    start: Span,
) -> Result<Pattern, ParseError> {
    match word {
        "not" | "maybe" | "contains" | "within" | "after" | "before" => {
            parse_modifier_primary(cursor, word, start)
        }
        "and" | "or" | "any" | "some" | "every" => parse_combinator_primary(cursor, word, start),
        "if" | "bubble" | "sequential" => parse_control_primary(cursor, word, start),
        "range" | "program" | "schema" => parse_builtin_primary(cursor, word, start),
        "true" | "false" => {
            let value = cursor.expect_bool("boolean")?;
            Ok(Pattern {
                span: cursor.previous_span(),
                kind: PatternKind::Bool(value),
            })
        }
        "null" => {
            cursor.bump();
            Ok(Pattern {
                span: start,
                kind: PatternKind::Null,
            })
        }
        _ => parse_node_primary(cursor, start),
    }
}

fn parse_modifier_primary(
    cursor: &mut Cursor<'_>,
    word: &str,
    start: Span,
) -> Result<Pattern, ParseError> {
    cursor.bump();
    let inner = parse_primary(cursor)?;
    let span = start.join(inner.span);
    let kind = match word {
        "not" => PatternKind::Not(Box::new(inner)),
        "maybe" => PatternKind::Maybe(Box::new(inner)),
        "contains" => PatternKind::Contains(Box::new(inner)),
        "within" => PatternKind::Within(Box::new(inner)),
        "after" => PatternKind::After(Box::new(inner)),
        _ => PatternKind::Before(Box::new(inner)),
    };
    Ok(Pattern { span, kind })
}

fn parse_combinator_primary(
    cursor: &mut Cursor<'_>,
    word: &str,
    start: Span,
) -> Result<Pattern, ParseError> {
    cursor.bump();
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    if matches!(word, "and" | "or") {
        let items = parse_pattern_list(cursor, &TokenKind::RBrace)?;
        let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
        let kind = if word == "and" {
            PatternKind::And(items)
        } else {
            PatternKind::Or(items)
        };
        return Ok(Pattern {
            span: start.join(closing),
            kind,
        });
    }
    let inner = parse_pattern(cursor)?;
    let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
    let kind = match word {
        "any" => PatternKind::Any(Box::new(inner)),
        "some" => PatternKind::Some(Box::new(inner)),
        _ => PatternKind::Every(Box::new(inner)),
    };
    Ok(Pattern {
        span: start.join(closing),
        kind,
    })
}

fn parse_control_primary(
    cursor: &mut Cursor<'_>,
    word: &str,
    start: Span,
) -> Result<Pattern, ParseError> {
    cursor.bump();
    match word {
        "if" => {
            cursor.expect(&TokenKind::LParen, "`(`")?;
            let condition = parse_condition(cursor)?;
            cursor.expect(&TokenKind::RParen, "`)`")?;
            let then_branch = parse_primary(cursor)?;
            let (else_branch, end) = if cursor.at_word("else") {
                cursor.bump();
                let branch = parse_primary(cursor)?;
                let span = branch.span;
                (Some(Box::new(branch)), span)
            } else {
                (None, then_branch.span)
            };
            Ok(Pattern {
                span: start.join(end),
                kind: PatternKind::If {
                    condition: Box::new(condition),
                    then_branch: Box::new(then_branch),
                    else_branch,
                },
            })
        }
        "bubble" => {
            let mut inherited = Vec::new();
            if cursor.at(&TokenKind::LParen) {
                cursor.bump();
                loop {
                    inherited.push(cursor.expect_metavar("metavariable")?);
                    if !cursor.eat(&TokenKind::Comma) {
                        break;
                    }
                }
                cursor.expect(&TokenKind::RParen, "`)`")?;
            }
            cursor.expect(&TokenKind::LBrace, "`{`")?;
            let body = parse_pattern(cursor)?;
            let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
            Ok(Pattern {
                span: start.join(closing),
                kind: PatternKind::Bubble {
                    inherited,
                    body: Box::new(body),
                },
            })
        }
        _ => {
            cursor.expect(&TokenKind::LBrace, "`{`")?;
            let items = parse_pattern_list(cursor, &TokenKind::RBrace)?;
            let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
            Ok(Pattern {
                span: start.join(closing),
                kind: PatternKind::Sequential(items),
            })
        }
    }
}

fn parse_builtin_primary(
    cursor: &mut Cursor<'_>,
    word: &str,
    start: Span,
) -> Result<Pattern, ParseError> {
    cursor.bump();
    cursor.expect(&TokenKind::LParen, "`(`")?;
    if word == "program" {
        let (fields, closing) = parse_fields(cursor, true)?;
        return Ok(Pattern {
            span: start.join(closing),
            kind: PatternKind::Program(fields),
        });
    }
    let (args, closing) = parse_named_args(cursor, false)?;
    let kind = if word == "range" {
        PatternKind::Range(args)
    } else {
        PatternKind::Schema(args)
    };
    Ok(Pattern {
        span: start.join(closing),
        kind,
    })
}

fn parse_node_primary(cursor: &mut Cursor<'_>, start: Span) -> Result<Pattern, ParseError> {
    if !matches!(cursor.peek_at(1).kind, TokenKind::LParen) {
        return Err(cursor.error("pattern"));
    }
    let kind = cursor.expect_ident("node kind")?;
    cursor.expect(&TokenKind::LParen, "`(`")?;
    let (fields, closing) = parse_fields(cursor, true)?;
    Ok(Pattern {
        span: start.join(closing),
        kind: PatternKind::Node { kind, fields },
    })
}

fn parse_pattern_list(
    cursor: &mut Cursor<'_>,
    close: &TokenKind,
) -> Result<Vec<Pattern>, ParseError> {
    let mut items = Vec::new();
    loop {
        if cursor.at(close) {
            break;
        }
        items.push(parse_pattern(cursor)?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
    }
    Ok(items)
}

fn parse_fields(
    cursor: &mut Cursor<'_>,
    allow_empty: bool,
) -> Result<(Vec<Field>, Span), ParseError> {
    let mut fields = Vec::new();
    if cursor.at(&TokenKind::RParen) {
        if !allow_empty {
            return Err(cursor.error("field"));
        }
        let closing = cursor.bump().span;
        return Ok((fields, closing));
    }
    loop {
        let name = cursor.expect_ident("field name")?;
        cursor.expect(&TokenKind::Eq, "`=`")?;
        let pattern = parse_pattern(cursor)?;
        let span = name.span.join(pattern.span);
        fields.push(Field {
            name,
            pattern,
            span,
        });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
        if cursor.at(&TokenKind::RParen) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RParen, "`)`")?;
    Ok((fields, closing))
}

fn parse_named_args(
    cursor: &mut Cursor<'_>,
    allow_empty: bool,
) -> Result<(Vec<NamedArg>, Span), ParseError> {
    let mut args = Vec::new();
    if cursor.at(&TokenKind::RParen) {
        if !allow_empty {
            return Err(cursor.error("argument"));
        }
        let closing = cursor.bump().span;
        return Ok((args, closing));
    }
    loop {
        let name = cursor.expect_ident("argument name")?;
        cursor.expect(&TokenKind::Eq, "`=`")?;
        let value = parse_value(cursor)?;
        let span = name.span.join(value.span);
        args.push(NamedArg { name, value, span });
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
        if cursor.at(&TokenKind::RParen) {
            break;
        }
    }
    let closing = cursor.expect(&TokenKind::RParen, "`)`")?;
    Ok((args, closing))
}

fn parse_conditions(cursor: &mut Cursor<'_>) -> Result<Vec<Condition>, ParseError> {
    if cursor.at(&TokenKind::RBrace) {
        return Err(cursor.error("condition"));
    }
    let mut conditions = Vec::new();
    loop {
        conditions.push(parse_condition(cursor)?);
        if !cursor.eat(&TokenKind::Comma) {
            break;
        }
        if cursor.at(&TokenKind::RBrace) {
            break;
        }
    }
    Ok(conditions)
}

fn parse_condition(cursor: &mut Cursor<'_>) -> Result<Condition, ParseError> {
    let start = cursor.peek().span;
    if cursor.at(&TokenKind::Bang) {
        let bang = cursor.bump().span;
        let inner = parse_condition(cursor)?;
        return Ok(Condition {
            span: bang.join(inner.span),
            kind: ConditionKind::Not(Box::new(inner)),
        });
    }
    let is_and = cursor.at_word("and");
    if is_and || cursor.at_word("or") {
        cursor.bump();
        cursor.expect(&TokenKind::LBrace, "`{`")?;
        let conditions = parse_conditions(cursor)?;
        let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
        let kind = if is_and {
            ConditionKind::And(conditions)
        } else {
            ConditionKind::Or(conditions)
        };
        return Ok(Condition {
            span: start.join(closing),
            kind,
        });
    }
    if cursor.at_word("if") {
        return parse_if_condition(cursor, start);
    }
    if cursor.at_word("register_diagnostic") && matches!(cursor.peek_at(1).kind, TokenKind::LParen)
    {
        cursor.bump();
        cursor.expect(&TokenKind::LParen, "`(`")?;
        let (args, closing) = parse_named_args(cursor, true)?;
        return Ok(Condition {
            span: start.join(closing),
            kind: ConditionKind::DiagnosticCall(args),
        });
    }
    if matches!(cursor.peek().kind, TokenKind::Metavar(_))
        && matches!(
            &cursor.peek_at(1).kind,
            TokenKind::Eq | TokenKind::PlusEq | TokenKind::FatArrow
        )
    {
        let name = cursor.expect_metavar("metavariable")?;
        let operator = cursor.bump();
        match operator.kind {
            TokenKind::Eq => {
                let value = parse_value(cursor)?;
                let span = name.span.join(value.span);
                return Ok(Condition {
                    span,
                    kind: ConditionKind::Assign { name, value },
                });
            }
            TokenKind::PlusEq => {
                let value = parse_value(cursor)?;
                let span = name.span.join(value.span);
                return Ok(Condition {
                    span,
                    kind: ConditionKind::Append { name, value },
                });
            }
            _ => {
                let replacement = parse_rewrite_target(cursor)?;
                let span = name.span.join(replacement.span());
                return Ok(Condition {
                    span,
                    kind: ConditionKind::Rewrite { name, replacement },
                });
            }
        }
    }
    let subject = parse_postfix(cursor)?;
    cursor.expect(&TokenKind::MatchOp, "`<:`")?;
    let pattern = parse_pattern(cursor)?;
    let span = subject.span.join(pattern.span);
    Ok(Condition {
        span,
        kind: ConditionKind::Match {
            subject: Box::new(subject),
            pattern: Box::new(pattern),
        },
    })
}

fn parse_if_condition(cursor: &mut Cursor<'_>, start: Span) -> Result<Condition, ParseError> {
    cursor.bump();
    cursor.expect(&TokenKind::LParen, "`(`")?;
    let condition = parse_condition(cursor)?;
    cursor.expect(&TokenKind::RParen, "`)`")?;
    cursor.expect(&TokenKind::LBrace, "`{`")?;
    let then_conditions = parse_conditions(cursor)?;
    let then_close = cursor.expect(&TokenKind::RBrace, "`}`")?;
    let (else_conditions, end) = if cursor.at_word("else") {
        cursor.bump();
        cursor.expect(&TokenKind::LBrace, "`{`")?;
        let items = parse_conditions(cursor)?;
        let closing = cursor.expect(&TokenKind::RBrace, "`}`")?;
        (Some(items), closing)
    } else {
        (None, then_close)
    };
    Ok(Condition {
        span: start.join(end),
        kind: ConditionKind::If {
            condition: Box::new(condition),
            then_conditions,
            else_conditions,
        },
    })
}

fn parse_value(cursor: &mut Cursor<'_>) -> Result<Value, ParseError> {
    let mut value = parse_value_primary(cursor)?;
    while cursor.at(&TokenKind::LBracket) {
        cursor.bump();
        let minus = if cursor.at(&TokenKind::Minus) {
            Some(cursor.bump().span)
        } else {
            None
        };
        let number = cursor.expect_integer("integer index")?;
        let index_span = minus.map_or(number.span, |sign| sign.join(number.span));
        let closing = cursor.expect(&TokenKind::RBracket, "`]`")?;
        let span = value.span.join(closing);
        let index = NumberLiteral::new(minus.is_some(), number.text, index_span);
        value = Value {
            span,
            kind: ValueKind::Index {
                base: Box::new(value),
                index,
            },
        };
    }
    Ok(value)
}

fn parse_value_primary(cursor: &mut Cursor<'_>) -> Result<Value, ParseError> {
    if matches!(cursor.peek().kind, TokenKind::String(_)) {
        let literal = cursor.expect_string("string")?;
        let span = literal.span;
        return Ok(Value {
            span,
            kind: ValueKind::String(literal),
        });
    }
    if matches!(cursor.peek().kind, TokenKind::Number(_)) {
        let number = cursor.expect_number("number")?;
        let span = number.span;
        return Ok(Value {
            span,
            kind: ValueKind::Number(number),
        });
    }
    if cursor.at(&TokenKind::Minus) {
        let minus = cursor.bump().span;
        let number = cursor.expect_number("number after `-`")?;
        let span = minus.join(number.span);
        return Ok(Value {
            span,
            kind: ValueKind::Number(NumberLiteral::new(true, number.text, span)),
        });
    }
    if cursor.at_word("true") || cursor.at_word("false") {
        let value = cursor.expect_bool("boolean")?;
        return Ok(Value {
            span: cursor.previous_span(),
            kind: ValueKind::Bool(value),
        });
    }
    if cursor.eat_word("null") {
        return Ok(Value {
            span: cursor.previous_span(),
            kind: ValueKind::Null,
        });
    }
    if matches!(cursor.peek().kind, TokenKind::Metavar(_)) {
        let name = cursor.expect_metavar("metavariable")?;
        let span = name.span;
        return Ok(Value {
            span,
            kind: ValueKind::Metavar(name),
        });
    }
    if matches!(cursor.peek().kind, TokenKind::PathPattern(_)) {
        let literal = cursor.expect_path_pattern("path pattern")?;
        let span = literal.span;
        return Ok(Value {
            span,
            kind: ValueKind::PathPattern(literal),
        });
    }
    if cursor.at(&TokenKind::LBracket) {
        let open = cursor.bump().span;
        let mut items = Vec::new();
        loop {
            if cursor.at(&TokenKind::RBracket) {
                break;
            }
            items.push(parse_value(cursor)?);
            if !cursor.eat(&TokenKind::Comma) {
                break;
            }
        }
        let closing = cursor.expect(&TokenKind::RBracket, "`]`")?;
        return Ok(Value {
            span: open.join(closing),
            kind: ValueKind::List(items),
        });
    }
    Err(cursor.error("value"))
}
