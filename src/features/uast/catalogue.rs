//! UAST 0.2 catalogue registry for kinds, fields, contextual field names, and matchable fields.
//!
//! The registry mirrors `wiki/references/uast.md`: the code catalogue, extension kinds, and the
//! Document UAST catalogue (data and markup). Every documented field is matchable in node patterns;
//! envelope `native_kind` metadata is not a field of core nodes, while `unknown` exposes
//! `native_kind`, `text`, and `children` as ordinary fields.

use std::fmt;

use crate::features::uast::node::Kind;

/// Coarse field value shape documented for a catalogue field.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FieldShape {
    /// A node value.
    Node,
    /// A list of nodes.
    NodeList,
    /// A string value.
    String,
    /// A list of strings.
    StringList,
    /// A number value.
    Number,
    /// A boolean value.
    Boolean,
}

impl fmt::Display for FieldShape {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Node => "node",
            Self::NodeList => "list<node>",
            Self::String => "string",
            Self::StringList => "list<string>",
            Self::Number => "number",
            Self::Boolean => "boolean",
        })
    }
}

/// One documented field of a node kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldInfo {
    pub(crate) name: &'static str,
    pub(crate) shape: FieldShape,
    pub(crate) nullable: bool,
}

impl FieldInfo {
    /// Returns the documented field name.
    pub const fn name(self) -> &'static str {
        self.name
    }

    /// Returns the documented value shape.
    pub const fn shape(self) -> FieldShape {
        self.shape
    }

    /// Returns whether the field may be `null`.
    pub const fn nullable(self) -> bool {
        self.nullable
    }
}

impl fmt::Display for FieldInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.name, self.shape)?;
        if self.nullable {
            f.write_str(" | null")?;
        }
        Ok(())
    }
}

/// Registry lookups for the UAST 0.2 catalogue.
pub struct Catalogue;

impl Catalogue {
    /// Resolves a case-sensitive kind name to its catalogue kind.
    pub fn kind(name: &str) -> Option<Kind> {
        Kind::parse(name)
    }

    /// Returns the documented fields of `kind` in catalogue order.
    ///
    /// These names are the contextual field-name vocabulary for node patterns; keyword spellings
    /// such as `pattern` and contextual identifiers such as `test` resolve by name alone.
    pub const fn fields(kind: Kind) -> &'static [FieldInfo] {
        fields_for(kind)
    }

    /// Returns the documented field metadata for `name` on `kind`.
    pub fn field(kind: Kind, name: &str) -> Option<&'static FieldInfo> {
        Self::fields(kind).iter().find(|info| info.name == name)
    }

    /// Returns the fields that node patterns may constrain on `kind`.
    ///
    /// Every documented field is matchable; envelope `native_kind` metadata is excluded from
    /// core nodes and only `unknown` exposes `native_kind` as a field.
    pub const fn matchable_fields(kind: Kind) -> &'static [FieldInfo] {
        fields_for(kind)
    }

    /// Returns matchable field metadata for `name` on `kind`.
    pub fn matchable_field(kind: Kind, name: &str) -> Option<&'static FieldInfo> {
        Self::field(kind, name)
    }

    /// Returns whether `name` is a documented field on at least one kind.
    pub fn is_known_field_name(name: &str) -> bool {
        Kind::ALL
            .iter()
            .any(|kind| Self::field(*kind, name).is_some())
    }

    pub(crate) fn field_with_index(kind: Kind, name: &str) -> Option<(usize, &'static FieldInfo)> {
        Self::fields(kind)
            .iter()
            .enumerate()
            .find(|(_, info)| info.name == name)
    }
}

macro_rules! req {
    ($name:literal, $shape:ident) => {
        FieldInfo {
            name: $name,
            shape: FieldShape::$shape,
            nullable: false,
        }
    };
}

macro_rules! opt {
    ($name:literal, $shape:ident) => {
        FieldInfo {
            name: $name,
            shape: FieldShape::$shape,
            nullable: true,
        }
    };
}

// `attribute` is shared by code (attributes/decorators) and markup (element attributes) with
// different documented fields. The registry exposes the union so both field sets remain valid
// node-pattern fields; family-exclusive fields are nullable so either family can omit the other.
#[allow(clippy::too_many_lines)]
const fn fields_for(kind: Kind) -> &'static [FieldInfo] {
    match kind {
        // Structure and roots (program and document share the root shape).
        Kind::Program | Kind::Document => &[
            req!("path", String),
            req!("language", String),
            req!("body", NodeList),
            req!("comments", NodeList),
        ],
        Kind::Block => &[req!("body", NodeList)],
        Kind::Comment => &[req!("kind", String), req!("text", String)],
        Kind::Unknown => &[
            req!("native_kind", String),
            req!("text", String),
            req!("children", NodeList),
        ],

        // Declarations.
        Kind::FunctionDefinition => &[
            opt!("name", Node),
            req!("parameters", NodeList),
            opt!("body", Node),
            opt!("return_type", Node),
            req!("type_parameters", NodeList),
            req!("attributes", NodeList),
            opt!("visibility", String),
            req!("async", Boolean),
            req!("generator", Boolean),
            req!("style", String),
        ],
        Kind::LambdaExpression => &[
            req!("parameters", NodeList),
            req!("body", Node),
            req!("async", Boolean),
            opt!("return_type", Node),
        ],
        Kind::Parameter => &[
            req!("pattern", Node),
            opt!("type", Node),
            opt!("default", Node),
            req!("variadic", Boolean),
            req!("mutable", Boolean),
            req!("receiver", Boolean),
        ],
        Kind::ClassDefinition => &[
            opt!("name", Node),
            req!("type_parameters", NodeList),
            opt!("extends", Node),
            req!("implements", NodeList),
            req!("body", NodeList),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::InterfaceDefinition => &[
            opt!("name", Node),
            req!("type_parameters", NodeList),
            req!("extends", NodeList),
            req!("body", NodeList),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::StructDefinition => &[
            opt!("name", Node),
            req!("type_parameters", NodeList),
            req!("fields", NodeList),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::EnumDefinition => &[
            opt!("name", Node),
            req!("type_parameters", NodeList),
            req!("members", NodeList),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::EnumMember => &[
            req!("name", Node),
            opt!("value", Node),
            req!("attributes", NodeList),
        ],
        Kind::TypeAlias => &[
            opt!("name", Node),
            req!("type_parameters", NodeList),
            opt!("type", Node),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::VariableDeclaration => &[
            req!("pattern", Node),
            opt!("type", Node),
            opt!("value", Node),
            req!("kind", String),
            req!("mutable", Boolean),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::FieldDefinition => &[
            req!("name", Node),
            opt!("type", Node),
            opt!("value", Node),
            req!("attributes", NodeList),
            opt!("visibility", String),
        ],
        Kind::ImportStatement => &[
            req!("source", String),
            req!("specifiers", NodeList),
            req!("type_only", Boolean),
        ],
        Kind::ImportSpecifier => &[req!("name", String), opt!("alias", String)],
        Kind::ExportStatement => &[
            opt!("declaration", Node),
            req!("specifiers", StringList),
            opt!("source", String),
            req!("default", Boolean),
        ],
        Kind::ModuleDefinition => &[
            req!("name", Node),
            opt!("body", Node),
            opt!("visibility", String),
        ],
        Kind::Attribute => &[
            req!("name", String),
            opt!("arguments", String),
            opt!("syntax", String),
            opt!("local_name", String),
            opt!("namespace", String),
            opt!("value", Node),
        ],

        // Types.
        Kind::TypeReference => &[req!("name", String), req!("type_arguments", NodeList)],
        Kind::UnionType | Kind::IntersectionType | Kind::ObjectType => &[req!("members", NodeList)],
        Kind::FunctionType => &[req!("parameters", NodeList), req!("return_type", Node)],
        Kind::LiteralType => &[req!("value", String)],
        Kind::TupleType | Kind::ArrayLiteral | Kind::TuplePattern | Kind::ArrayPattern => {
            &[req!("elements", NodeList)]
        }
        Kind::TypeParameter => &[
            req!("name", Node),
            req!("bounds", NodeList),
            opt!("default", Node),
        ],

        // Statements and expressions.
        Kind::ExpressionStatement | Kind::TryExpression | Kind::AwaitExpression => {
            &[req!("expression", Node)]
        }
        Kind::ReturnStatement => &[opt!("value", Node)],
        Kind::IfExpression => &[
            req!("test", Node),
            req!("consequent", Node),
            opt!("alternate", Node),
        ],
        Kind::MatchExpression => &[req!("subject", Node), req!("arms", NodeList)],
        Kind::MatchArm => &[
            req!("pattern", Node),
            opt!("guard", Node),
            req!("body", Node),
            req!("fallthrough", Boolean),
        ],
        Kind::LoopStatement => &[
            req!("kind", String),
            opt!("init", Node),
            opt!("test", Node),
            opt!("update", Node),
            opt!("pattern", Node),
            opt!("iterable", Node),
            req!("body", Node),
        ],
        Kind::BreakStatement | Kind::ContinueStatement => &[opt!("label", Node)],
        Kind::TryStatement => &[
            req!("body", Node),
            opt!("handler", Node),
            opt!("finalizer", Node),
        ],
        Kind::CatchClause => &[opt!("parameter", Node), req!("body", Node)],
        Kind::ThrowStatement => &[req!("value", Node)],
        Kind::Assignment => &[
            req!("left", Node),
            req!("operator", String),
            req!("right", Node),
        ],
        Kind::Identifier | Kind::Alias => &[req!("name", String)],
        Kind::Literal => &[req!("kind", String), req!("value", String)],
        Kind::TemplateString => &[req!("parts", NodeList)],
        Kind::ObjectLiteral => &[req!("properties", NodeList), opt!("type_name", String)],
        Kind::Property => &[
            req!("key", Node),
            req!("value", Node),
            req!("shorthand", Boolean),
            req!("computed", Boolean),
        ],
        Kind::CallExpression => &[
            req!("callee", Node),
            req!("arguments", NodeList),
            req!("type_arguments", NodeList),
        ],
        Kind::MemberExpression => &[
            req!("object", Node),
            req!("property", Node),
            req!("optional", Boolean),
        ],
        Kind::IndexExpression => &[req!("object", Node), req!("index", Node)],
        Kind::BinaryExpression => &[
            req!("operator", String),
            req!("left", Node),
            req!("right", Node),
        ],
        Kind::UnaryExpression | Kind::UpdateExpression => &[
            req!("operator", String),
            req!("operand", Node),
            req!("prefix", Boolean),
        ],
        Kind::YieldExpression | Kind::JsxExpression => &[opt!("expression", Node)],
        Kind::NewExpression => &[
            req!("constructor", Node),
            req!("arguments", NodeList),
            req!("type_arguments", NodeList),
        ],
        Kind::TypeAssertion | Kind::CastExpression => {
            &[req!("expression", Node), req!("type", Node)]
        }
        Kind::MacroInvocation => &[
            req!("name", String),
            req!("arguments", String),
            req!("delimiter", String),
        ],

        // Patterns.
        Kind::IdentifierPattern => &[req!("name", String), req!("mutable", Boolean)],
        Kind::WildcardPattern => &[],
        Kind::LiteralPattern => &[req!("literal", Node)],
        Kind::ObjectPattern => &[req!("properties", NodeList), opt!("rest", Node)],
        Kind::StructPattern => &[
            req!("type_name", String),
            req!("fields", NodeList),
            opt!("rest", Node),
        ],
        Kind::RestPattern => &[opt!("pattern", Node)],
        Kind::OrPattern => &[req!("alternatives", NodeList)],

        // Language extension kinds.
        Kind::RustImplBlock => &[
            req!("type", Node),
            opt!("trait", Node),
            req!("body", NodeList),
            req!("attributes", NodeList),
        ],
        Kind::JsxElement => &[
            req!("tag", String),
            req!("attributes", NodeList),
            req!("children", NodeList),
        ],
        Kind::JsxAttribute => &[req!("name", String), opt!("value", Node)],

        // Document UAST: data.
        Kind::Mapping => &[
            req!("entries", NodeList),
            opt!("anchor", String),
            opt!("tag", String),
        ],
        Kind::Entry => &[req!("key", Node), req!("value", Node)],
        Kind::Sequence => &[
            req!("items", NodeList),
            opt!("anchor", String),
            opt!("tag", String),
        ],
        Kind::Scalar => &[
            req!("kind", String),
            req!("value", String),
            req!("raw", String),
            opt!("anchor", String),
            opt!("tag", String),
        ],

        // Document UAST: markup.
        Kind::Element => &[
            req!("name", String),
            req!("local_name", String),
            opt!("namespace", String),
            req!("attributes", NodeList),
            req!("children", NodeList),
            req!("implied", Boolean),
            req!("void", Boolean),
        ],
        Kind::Text => &[
            req!("text", String),
            req!("raw", String),
            req!("kind", String),
        ],
        Kind::ProcessingInstruction => &[req!("target", String), opt!("data", String)],
        Kind::Doctype => &[req!("text", String)],
    }
}
