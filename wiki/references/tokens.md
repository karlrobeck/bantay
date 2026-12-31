# Tokens

This page lists every token recognized in `.bantay` rule files and `*.test.bantay` test files in
v0.1.0. Tokens are defined with regular expressions where applicable. Keywords are lexed as
identifiers and matched case-sensitively; see
[Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords) for the reserved word list.
The grammar that consumes these tokens is in
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax).

- Rule and test files are UTF-8; rule files use LF line endings, and test files use LF line endings
  (a carriage return in a test file is a lexical error). Tokens carry 0-based byte offsets and
  1-based line/column positions.
- `TEXT` and `PARAM` are test-file-only tokens; all other tokens are shared with rule files.
- Snippet, regex, string, `TEXT`, path-pattern, JSONPath, and XPath bodies have their own contents;
  DSL keywords and comments are not recognized inside them (except metavariable placeholders in
  snippets and template placeholders in parameterized template fields).

## Trivia

| Token | Lexeme | Notes |
| --- | --- | --- |
| `WHITESPACE` | Rule files: `[ \t\r\n]+`; test files: `[ \t\n]+` | Insignificant except for token separation and line/column tracking. Rule files use LF line endings but lex a stray CR as whitespace; test files reject carriage returns as lexical errors before trivia |
| `LINE_COMMENT` | `//` through end of line | `///` is an ordinary line comment; the newline is not part of the comment |
| `BLOCK_COMMENT` | `/* ... */` | Does not nest; an unterminated block comment is a lexical error |

## Identifiers and keywords

| Token | Lexeme | Notes |
| --- | --- | --- |
| `IDENT` | `[A-Za-z_][A-Za-z0-9_]*` | Rule IDs, metadata keys, named arguments, UAST kinds and fields, language IDs, keywords before keyword recognition; field names and named-argument keys accept keyword spellings as contextual identifiers |
| `KEYWORD` | `IDENT` matching a reserved word | There are 29 active keywords and a reserved-for-future list; accepted as field names and named-argument keys in contextual positions; see [Keywords](https://github.com/karlrobeck/bantay/wiki/Reference-Keywords) |

Identifiers are ASCII in v0.1.0. Hyphens are not valid in identifiers (the rule ID
convention is snake_case). Language IDs (`rust`, `typescript`, `javascript` for code; `json`,
`yaml`, `toml` for data; `xml`, `html` for markup) are contextual identifiers, not reserved
keywords. Profile IDs (`openapi`, `json_schema`, `compose`, `kubernetes`) are contextual
identifiers in `profile` metadata.

## Metavariables

| Token | Lexeme | Notes |
| --- | --- | --- |
| `METAVAR` | `$` followed by a name matching `[A-Za-z_][A-Za-z0-9_]*` and not `_`, or `${` `name` `}` where `name` matches `[A-Za-z_][A-Za-z0-9_]*` and is not `_` | `$message`, `${name}Class`; binds or references a capture |
| `ANON_METAVAR` | `$_` | Anonymous capture; matches without binding |
| `SPREAD_METAVAR` | `$...` | Spread capture; zero or more nodes where a list is accepted |

- `$program`, `$document`, and `$filename` are predefined metavariables: the code root `program`
  node, the document root `document` node, and the current repository-relative path. They are not
  user-defined identifiers and are exempt from the keyword restriction on metavariable names.
- Metavariables whose name starts with `bantay_` (`$bantay_*`) are reserved for the implementation.
- `$name` and `${name}` are equivalent naming forms; the braced form disambiguates a name adjacent
  to identifier characters. `${_}` is not a valid metavariable (use `$_`); it is a lexical error.
- In path patterns, `{name}` captures bind the metavariable `$name`; they are not separate tokens.
- A `$` not followed by a valid metavariable form is a lexical error.

## Literals

### Strings

| Token | Lexeme | Notes |
| --- | --- | --- |
| `STRING` | `"..."` | Single-line; escapes below; used for metadata text, messages, literal patterns, and named-argument values |

| Escape | Meaning |
| --- | --- |
| `\"` | Double quote |
| `\\` | Backslash |
| `\n` | Newline (U+000A) |
| `\r` | Carriage return (U+000D) |
| `\t` | Horizontal tab (U+0009) |
| `\0` | Null character (U+0000) |
| `\u{HEX}` | Unicode scalar value; 1–6 hexadecimal digits, must be a valid scalar value |

Any other escape sequence is a lexical error, as is an unescaped newline inside a string.

### Test-file literals

| Token | Lexeme | Notes |
| --- | --- | --- |
| `TEXT` | `"""..."""` or `'''...'''` | Test files only. Raw text: no escape processing, `$` metavariable substitution, or placeholder expansion in the lexer. The first newline immediately after the opening delimiter is trimmed; remaining indentation and trailing newlines are preserved (no dedent). Content cannot contain the matching closing delimiter; use the alternate delimiter or an external fixture file. Carriage returns are lexical errors. |
| `PARAM` | `@{name}` | Test files only. Standalone placeholder token; `name` matches `[A-Za-z_][A-Za-z0-9_]*` and is not an active or future-reserved keyword. Inside `STRING`, `TEXT`, and `PATH_PATTERN` token values in parameterized template fields, exact `@{name}` sequences are recognized by the template pass; write `@@{name}` for a literal `@{name}`. |

- `TEXT` and the existing `STRING` token are both valid for single-line fixture or expected-output
  text; `STRING` uses the escape rules above. `STRING` itself is unchanged.
- `PARAM` is only a standalone token outside literals. In parameterized template fields, `@{` that
  does not form a valid placeholder or `@@{name}` escape is a validation error; in non-parameterized
  cases, `@` and braces are ordinary characters inside fixture literals, and standalone `PARAM` is a
  validation error.
- Outside test files, `@` and single-quoted `'''` remain reserved characters as described below.

### Snippets

| Token | Lexeme | Notes |
| --- | --- | --- |
| `SNIPPET` | `` `...` `` | Target-language code; may span multiple lines; when the rule's effective language set is non-empty, valid only in code-family rules with exactly one code language; empty-set rules are skipped |
| `LANGUAGE_SNIPPET` | `rust"..."`, `typescript"..."`, or `javascript"..."` (no whitespace between the language ID and `"`) | Target-language code tagged with its language; single-line; valid in multi-language rules and anywhere a snippet is accepted |

Inside a backtick snippet:

- `\``, `\$`, and `\\` escape a backtick, a dollar sign, and a backslash respectively. All other
  backslashes are literal characters passed to the target-language parser.
- Unescaped `$name`, `${name}`, `$_`, and `$...` are metavariable placeholders extracted before the
  snippet is parsed in the target language.
- Unescaped `//`, `/*`, and keywords are target-language text, not DSL syntax. A backtick must be
  escaped as `\``; the escaped backtick becomes a target-language backtick.

Inside a language-tagged snippet:

- `\"`, `\$`, and `\\` are the recognized escapes; all other backslashes are literal.
- Unescaped `$name`, `${name}`, `$_`, and `$...` are metavariable placeholders.
- Raw newlines are not allowed.

When the rule's effective language set is non-empty, a snippet whose language tag is not one of those
effective languages is a validation error. (An empty effective set skips the rule; see
[Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax).) Both snippet forms are lowered
to the [UAST](https://github.com/karlrobeck/bantay/wiki/Reference-UAST).

### Regular expressions

| Token | Lexeme | Notes |
| --- | --- | --- |
| `REGEX` | `r"..."` | Single-line regular expression passed verbatim to the Rust regex engine |

- The only escape recognized by the lexer is `\"`, denoting a literal quote character inside the
  regex. Any other backslash is copied together with the following character unchanged.
- An optional capture list follows the literal: `r"..."($a, $b)`. Groups are bound positionally to
  the listed metavariables; the number of listed metavariables must equal the number of capturing
  groups in the regex. Use non-capturing groups `(?:...)` when a group is needed only for grouping.
- Unescaped newlines are not allowed inside a regex literal; use the regex escape `\n`.
- Regex matching is full-text (anchored at both ends of the value).

### Path patterns

| Token | Lexeme | Notes |
| --- | --- | --- |
| `PATH_PATTERN` | `p"..."` | Repository-relative POSIX path pattern for file and layout rules and path conditions |

- Path-pattern contents are interpreted by the path matcher: literals, `*`, `?`, `**` segments,
  `{a,b}` alternations, and `{name}` captures.
- Escapes recognized by the lexer: `\"`, `\\`, `\*`, `\?`, `\{`, `\}`, `\[`, `\]`; any other
  escape is a lexical error (not a validation error; path-pattern semantic validation happens later).
- Raw newlines are not allowed.
- The full semantics, capture rules, and validation rules are in
  [File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions).

### Selector literals

| Token | Lexeme | Notes |
| --- | --- | --- |
| `JSONPATH` | `jp"..."` | Single-line JSONPath selector for data-family rules (`json`, `yaml`, `toml`) |
| `XPATH` | `xp"..."` | Single-line XPath selector for markup-family rules (`xml`, `html`) |

- Both literals are single-line. The only escape recognized by the lexer is `\"`, denoting a
  literal quote character; any other backslash is copied together with the following character
  unchanged.
- The body is passed to the selector engine verbatim: RFC 9535 JSONPath plus the documented
  JSONPath Plus subset (`~`, `@property` with bantay alias `@key`, `@path`) for `jp"..."` (see
  [Document formats](https://github.com/karlrobeck/bantay/wiki/Language-Document-Formats)), and an
  XPath 1.0 subset for `xp"..."`.
- Prefer single-quoted strings inside selector bodies (for example
  `jp"$.paths.*[?(@property == 'get')]"`) so double quotes do not need escaping.
- Selector bodies are not DSL code: keywords, comments, metavariables, and `p"..."`/`r"..."` rules
  do not apply inside them.
- CSS selector literals (`css"..."`) are not part of v0.1.0 and are reserved for a future version.
- Invalid selector syntax is a rule validation error, not a lexical error.

### Numbers, booleans, and null

| Token | Lexeme | Notes |
| --- | --- | --- |
| `NUMBER` | `[0-9]+` or `[0-9]+\.[0-9]+` | Integers and decimals; no sign, exponent, underscores, or radix prefixes in v0.1.0 |
| `INT` | Integer production of `NUMBER` | Expected by `limit` and list indices |
| `BOOL` | `true` or `false` | Keywords |
| `NULL` | `null` | Keyword |

Negative numbers are written with the `-` operator followed by a number (`-1`). A leading `+` is
not recognized. A decimal requires digits on both sides of `.`.

## Punctuation

| Token | Usage |
| --- | --- |
| `(` `)` | Grouping, node patterns, built-in calls, parameter lists, `range(...)` |
| `{` `}` | Rule body, `where` block, `layout` block, combinator blocks, snippet/path bodies |
| `[` `]` | List literals (`languages`, `tags`, values), pattern-position lists, list indexing |
| `,` | Separator in rule metadata, argument lists, value and pattern lists, combinator items, condition blocks, layout items; trailing comma allowed |
| `.` | Empty pattern/deletion marker on the right of a rewrite (`=> .`) |

## Operators

| Token | Meaning |
| --- | --- |
| `=>` | Rewrite: `pattern => replacement`, `pattern => .`, or a rewrite condition `$x => replacement` |
| `<:` | Match: `value <: pattern` inside a condition |
| `=` | Metadata value, node field binding, named argument, metavariable assignment, or layout `message` |
| `+=` | Append to a list or concatenate to a string bound to a metavariable |
| `!` | Negates a condition (`! condition`) |
| `-` | Unary minus for negative numbers/indices (`-1`) |

`not` (a keyword) negates patterns; `!` negates conditions. They are not interchangeable.

## Reserved tokens and characters

The following characters are not valid in v0.1.0 outside strings, snippets, regexes, path patterns,
`TEXT`, and comments. They are reserved so future syntax can introduce them without breaking existing
rule files:

| Character | Reserved for |
| --- | --- |
| `;` | Statement terminators |
| `:` | Map/key-value literals and annotations |
| `@` | Annotations in rule files; `PARAM` (`@{name}`) in test files |
| `?` | Optional/conditional syntax |
| `\|` `&` | Symbolic boolean operators |
| `#` | Attributes |
| `~` | Future operators |
| `+` | Arithmetic/concatenation operator (only `+=` is valid) |
| `/` | Division (only comments `//` and `/*` use `/`) |
| `%` | Modulo |
| `<` `>` | Comparison/operators (only `<:` and `=>` are valid) |
| `'` | Single-quoted strings in rule files; alternate `TEXT` delimiter `'''` in test files |
| `\` | Escapes only inside string-like literals |

## Disambiguation and longest match

1. At `/`: `//` and `/*` are comments; a single `/` is a reserved character and an error.
2. At `$`: `${` opens a braced metavariable (whose name cannot be `_`); `$...` is a spread; `$_`
   is anonymous; `$name` is a named metavariable; any other continuation is a lexical error.
3. At `r`, `p`, `jp`, or `xp` immediately followed by `"`: lex a `REGEX`, `PATH_PATTERN`,
   `JSONPATH`, or `XPATH` respectively. Otherwise lex an `IDENT`.
4. At an identifier immediately followed by `"`: if the identifier is a code language ID
   (`rust`, `typescript`, `javascript`), lex a `LANGUAGE_SNIPPET`; otherwise lex the identifier and
   the string as separate tokens. Data and markup language IDs (`json`, `yaml`, `toml`, `xml`,
   `html`) do not form snippets.
5. Operators use longest match: `=>`, `<:`, and `+=` before `=`; then `!` and `-`.
6. Identifiers are lexed greedily, then matched against the keyword table case-sensitively.
7. In test files only: at `@`, `@{` followed by a valid parameter name and `}` lexes `PARAM`;
   any other `@` is a lexical error. At `'`, `'''` opens the alternate `TEXT` delimiter; any other
   `'` is a lexical error.
8. In test files only, `"""` at `"` opens `TEXT` before `STRING` is considered.
9. The contents of `STRING`, `SNIPPET`, `LANGUAGE_SNIPPET`, `REGEX`, `PATH_PATTERN`, `JSONPATH`,
   `XPATH`, and `TEXT` are scanned to their closing delimiter with the rules above; a newline in a
   single-line literal (all except `SNIPPET` and `TEXT`) is a lexical error. `TEXT` cannot contain
   the matching closing delimiter and rejects carriage returns.

## Lexical errors

| Error | Example |
| --- | --- |
| Unterminated string, snippet, language snippet, regex, path pattern, JSONPath, XPath, `TEXT`, or block comment | `"open`, `` `open ``, `r"open`, `jp"$.a`, `xp"//a`, `"""open`, `/* open` |
| Invalid escape sequence | `"\q"`, `p"\d"` |
| Invalid metavariable | `$1`, `$`, `${}`, `${_}` |
| Unknown or reserved character outside literals | `;`, `:`, `@` (in rule files), `?`, `#`, bare `/` |
| Invalid test-file placeholder or delimiter | `@{}`, `@{1x}`, `'x'`, stray `@` in a test file |
| Raw newline inside a single-line literal | a string, regex, path, JSONPath, or XPath literal split across lines |
| Carriage return in a test file | CRLF line ending or CR anywhere in the test file, including inside `TEXT` |
| Invalid Unicode scalar escape | `"\u{110000}"` |

Semantic validation of path patterns (empty patterns, absolute paths, `.`/`..` segments, invalid
captures/alternations) is described in
[File conventions](https://github.com/karlrobeck/bantay/wiki/Language-File-Conventions). Grammar-level
validation is in [Syntax](https://github.com/karlrobeck/bantay/wiki/Language-Syntax#validation-errors).
