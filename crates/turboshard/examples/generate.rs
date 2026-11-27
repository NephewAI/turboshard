//! Writes the config's JSON Schema and its Pkl package into a directory.

use std::collections::BTreeSet;
use std::path::PathBuf;

use schemars::schema_for;
use serde::Deserialize;
use serde_json::{Map, Value};
use turboshard::config::RawConfig;

/// Pkl words that can't name a property unquoted.
const KEYWORDS: [&str; 14] = [
    "if",
    "when",
    "for",
    "in",
    "is",
    "as",
    "class",
    "function",
    "new",
    "module",
    "null",
    "this",
    "import",
    "typealias",
];

/// Names the builtin host capabilities.
const BUILTIN_HOSTS: &str = r#""linux", "macos", "windows", "x64", "arm64""#;

/// A JSON Schema `type`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Kind {
    /// Text.
    String,
    /// A whole number.
    Integer,
    /// Any number.
    Number,
    /// True or false.
    Boolean,
    /// A list.
    Array,
    /// A map or a record.
    Object,
    /// Nothing.
    Null,
}

/// A JSON Schema integer `format`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Format {
    /// 0 to 255.
    Uint8,
    /// 0 to 65535.
    Uint16,
    /// 0 to 4294967295.
    Uint32,
    /// A signed 32-bit number.
    Int32,
    /// Anything else.
    #[serde(other)]
    Other,
}

/// The first paragraph of a description, as doc comment lines.
struct Doc(String);

/// One property of a Pkl class.
struct Property {
    /// The key as written in the config.
    key: String,
    /// What it means.
    doc: Doc,
    /// Its Pkl type.
    ty: String,
    /// What it starts as, when the schema says it must be something.
    default: Option<String>,
}

/// A Pkl class.
struct Class {
    /// Its name.
    name: String,
    /// What it means.
    doc: Doc,
    /// Its properties.
    props: Vec<Property>,
}

/// A Pkl typealias, with its constraint.
struct Alias {
    /// Its name.
    name: String,
    /// What it means.
    doc: Doc,
    /// The type it names.
    ty: String,
}

/// A key every variant of an object has.
struct BaseKey {
    /// The key as written in the config.
    key: String,
    /// Its schema.
    value: Value,
    /// Whether it must be set.
    needed: bool,
}

/// An object schema's keys, split by who needs them.
struct Shape {
    /// Keys every variant has, with whether they are required.
    base: Vec<BaseKey>,
    /// Each variant's keys, and the ones it requires.
    variants: Vec<Variant>,
}

/// One of the ways an object may be written.
struct Variant {
    /// Its keys, with their schemas.
    keys: Vec<(String, Value)>,
    /// The keys it must have.
    required: Vec<String>,
}

/// Renders the schema's definitions as Pkl.
struct Pkl<'a> {
    /// The schema's `$defs`.
    defs: &'a Map<String, Value>,
    /// Classes written so far.
    classes: Vec<Class>,
    /// Aliases written so far.
    aliases: Vec<Alias>,
}

/// A module property whose names Pkl checks against other keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Checked {
    /// Pools check their capabilities.
    Pools,
    /// Profiles check their pools.
    Profiles,
    /// Anything else.
    #[serde(other)]
    Neither,
}

impl Checked {
    /// How a key is checked.
    fn of(key: &str) -> Self {
        serde_json::from_value(Value::from(key)).unwrap_or(Self::Neither)
    }
}

impl Kind {
    /// The schema's type, if it names one.
    fn of(schema: &Value) -> Option<Self> {
        serde_json::from_value(schema.get("type")?.clone()).ok()
    }
}

impl Format {
    /// The schema's format.
    fn of(schema: &Value) -> Self {
        let format = schema.get("format").cloned().unwrap_or_default();
        serde_json::from_value(format).unwrap_or(Self::Other)
    }

    /// The format's lowest, highest and Pkl name.
    fn range(self) -> (i64, i64, &'static str) {
        match self {
            Self::Uint8 => (0, 255, "UInt8"),
            Self::Uint16 => (0, 65_535, "UInt16"),
            Self::Uint32 => (0, 4_294_967_295, "UInt32"),
            Self::Int32 => (-2_147_483_648, 2_147_483_647, "Int32"),
            Self::Other => (i64::MIN, i64::MAX, "Int"),
        }
    }
}

impl Doc {
    /// The description's first paragraph.
    fn of(schema: &Value) -> Self {
        let text = schema.get("description").and_then(Value::as_str);
        let first = text.and_then(|text| text.split("\n\n").next());
        Self(first.unwrap_or_default().to_owned())
    }

    /// The lines, each as a doc comment at an indent.
    fn lines(&self, indent: &str) -> String {
        let mut text = String::new();
        for line in self.0.lines() {
            text.push_str(indent);
            text.push_str("/// ");
            text.push_str(line);
            text.push('\n');
        }
        text
    }
}

impl Property {
    /// The property at an indent: two spaces in a class, none in the module.
    fn render(&self, indent: &str) -> String {
        let name = Pkl::member(&self.key);
        let default = self
            .default
            .as_ref()
            .map_or_else(String::new, |value| format!(" = {value}"));
        format!(
            "{}{indent}{name}: {}{default}\n",
            self.doc.lines(indent),
            self.ty
        )
    }
}

impl Class {
    /// The class as Pkl.
    fn render(&self) -> String {
        let props: String =
            self.props.iter().map(|prop| prop.render("  ")).collect();
        format!("{}class {} {{\n{props}}}\n", self.doc.lines(""), self.name)
    }
}

impl Alias {
    /// The alias as Pkl.
    fn render(&self) -> String {
        format!(
            "{}typealias {} = {}\n",
            self.doc.lines(""),
            self.name,
            self.ty
        )
    }
}

impl<'a> Pkl<'a> {
    /// A property name, quoted when Pkl needs it.
    fn member(key: &str) -> String {
        let plain = key.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')
            && !KEYWORDS.contains(&key)
            && !key.starts_with(|c: char| c.is_ascii_digit());
        if plain {
            key.to_owned()
        } else {
            format!("`{key}`")
        }
    }

    /// A name in `PascalCase`.
    fn pascal(text: &str) -> String {
        text.split(['-', '_'])
            .map(|word| {
                let mut chars = word.chars();
                chars.next().map_or_else(String::new, |first| {
                    first.to_uppercase().chain(chars).collect()
                })
            })
            .collect()
    }

    /// The name a `$ref` points at.
    fn reference(schema: &Value) -> Option<&str> {
        schema.get("$ref")?.as_str()?.rsplit('/').next()
    }

    /// Writes every definition.
    fn definitions(defs: &'a Map<String, Value>) -> Self {
        let mut pkl = Self {
            defs,
            classes: Vec::new(),
            aliases: Vec::new(),
        };
        for (name, schema) in defs {
            pkl.definition(name, schema);
        }
        pkl
    }

    /// One definition: a class, or an alias.
    fn definition(&mut self, name: &str, schema: &Value) {
        if Self::is_object(schema) {
            self.object(name, schema);
        } else {
            let ty = self.ty(name, schema);
            self.aliases.push(Alias {
                name: name.to_owned(),
                doc: Doc::of(schema),
                ty,
            });
        }
    }

    /// Whether a schema is an object with keys of its own.
    fn is_object(schema: &Value) -> bool {
        schema.get("properties").is_some()
            || Self::variants_of(schema).is_some_and(|all| {
                all.iter().all(|v| v.get("properties").is_some())
            })
    }

    /// The `oneOf` variants of a schema that are objects.
    fn variants_of(schema: &Value) -> Option<&Vec<Value>> {
        schema.get("oneOf")?.as_array().filter(|all| {
            all.iter().all(|one| Kind::of(one) == Some(Kind::Object))
        })
    }

    /// The keys of an object, and of each way it can be written.
    fn shape(schema: &Value) -> Shape {
        let required = Self::required(schema);
        let base = Self::keys(schema)
            .into_iter()
            .map(|(key, value)| {
                let needed = required.contains(&key);
                BaseKey { key, value, needed }
            })
            .collect();
        let variants = Self::variants_of(schema)
            .map(|all| {
                all.iter()
                    .map(|one| Variant {
                        keys: Self::keys(one),
                        required: Self::required(one),
                    })
                    .collect()
            })
            .unwrap_or_default();
        Shape { base, variants }
    }

    /// The `required` keys of an object schema.
    fn required(schema: &Value) -> Vec<String> {
        let list = schema.get("required").and_then(Value::as_array);
        list.into_iter()
            .flatten()
            .filter_map(|key| key.as_str().map(str::to_owned))
            .collect()
    }

    /// The `properties` of an object schema, in order.
    fn keys(schema: &Value) -> Vec<(String, Value)> {
        let props = schema.get("properties").and_then(Value::as_object);
        props
            .into_iter()
            .flatten()
            .map(|(key, value)| (key.clone(), value.clone()))
            .collect()
    }

    /// Writes an object as a class, and as an alias with a constraint when it has variants.
    fn object(&mut self, name: &str, schema: &Value) {
        let shape = Self::shape(schema);
        let props = self.class_props(name, &shape);
        let doc = Doc::of(schema);
        if shape.variants.is_empty() {
            self.classes.push(Class {
                name: name.to_owned(),
                doc,
                props,
            });
            return;
        }
        let shape_name = format!("{name}Shape");
        let rule = Self::exactly_one(&shape, &props);
        self.classes.push(Class {
            name: shape_name.clone(),
            doc: Doc(String::new()),
            props,
        });
        self.aliases.push(Alias {
            name: name.to_owned(),
            doc,
            ty: format!("{shape_name}({rule})"),
        });
    }

    /// A class's properties: the base keys, then each variant's keys not yet seen.
    fn class_props(&mut self, owner: &str, shape: &Shape) -> Vec<Property> {
        let mut props: Vec<Property> = Vec::new();
        for base in &shape.base {
            props.push(self.property(
                owner,
                &base.key,
                &base.value,
                base.needed,
            ));
        }
        for variant in &shape.variants {
            for (key, value) in &variant.keys {
                if props.iter().all(|have| have.key != *key) {
                    props.push(self.property(owner, key, value, false));
                }
            }
        }
        props
    }

    /// The constraint that exactly one variant's keys are set.
    fn exactly_one(shape: &Shape, props: &[Property]) -> String {
        let base: BTreeSet<&str> =
            shape.base.iter().map(|base| base.key.as_str()).collect();
        let needed: Vec<String> = shape
            .base
            .iter()
            .filter(|base| base.needed)
            .map(|base| format!("{} != null", Self::member(&base.key)))
            .collect();
        let ways: Vec<String> = shape
            .variants
            .iter()
            .map(|variant| Self::way(variant, &base, props, &needed))
            .collect();
        ways.join(" || ")
    }

    /// The constraint that one variant's keys are the only ones set.
    fn way(
        variant: &Variant,
        base: &BTreeSet<&str>,
        props: &[Property],
        needed: &[String],
    ) -> String {
        let own: BTreeSet<&str> =
            variant.keys.iter().map(|(key, _)| key.as_str()).collect();
        let set = variant
            .required
            .iter()
            .map(|key| format!("{} != null", Self::member(key)));
        let unset = props
            .iter()
            .filter(|prop| {
                !own.contains(prop.key.as_str())
                    && !base.contains(prop.key.as_str())
            })
            .map(|prop| format!("{} == null", Self::member(&prop.key)));
        let all: Vec<String> =
            needed.iter().cloned().chain(set).chain(unset).collect();
        format!("({})", all.join(" && "))
    }

    /// One property of a class: optional unless required.
    fn property(
        &mut self,
        owner: &str,
        key: &str,
        schema: &Value,
        needed: bool,
    ) -> Property {
        let ty = self.ty(&format!("{owner}{}", Self::pascal(key)), schema);
        let nullable = ty.ends_with('?');
        let ty = if needed || nullable {
            ty
        } else if ty.contains('|') {
            format!("({ty})?")
        } else {
            format!("{ty}?")
        };
        let default = self.fixed(schema);
        Property {
            key: key.to_owned(),
            doc: Doc::of(schema),
            ty,
            default,
        }
    }
}

impl Pkl<'_> {
    /// The schema a `$ref` points at, or the schema itself.
    fn resolved<'s>(&'s self, schema: &'s Value) -> &'s Value {
        Self::reference(schema)
            .and_then(|name| self.defs.get(name))
            .unwrap_or(schema)
    }

    /// The one value a number may have, when its bounds meet.
    fn fixed(&self, schema: &Value) -> Option<String> {
        let schema = self.resolved(schema);
        let low = schema.get("minimum")?;
        (schema.get("maximum") == Some(low)).then(|| low.to_string())
    }

    /// A schema as a Pkl type; inline objects become classes named from `owner`.
    fn ty(&mut self, owner: &str, schema: &Value) -> String {
        if let Some(name) = Self::reference(schema) {
            return name.to_owned();
        }
        if let Some(all) = schema.get("allOf").and_then(Value::as_array) {
            return all.first().map_or_else(
                || String::from("Any"),
                |one| self.ty(owner, one),
            );
        }
        if let Some(options) = Self::options(schema) {
            return self.union(owner, options);
        }
        self.plain(owner, schema)
    }

    /// The `anyOf` or `oneOf` of a schema, when it has no shared keys of its own.
    fn options(schema: &Value) -> Option<&Vec<Value>> {
        if schema.get("properties").is_some() {
            return None;
        }
        schema
            .get("anyOf")
            .or_else(|| schema.get("oneOf"))?
            .as_array()
    }

    /// Several types as one: a union, or an optional type when one is null.
    fn union(&mut self, owner: &str, options: &[Value]) -> String {
        let nullable =
            options.iter().any(|one| Kind::of(one) == Some(Kind::Null));
        let mut types: Vec<String> = Vec::new();
        for (index, one) in options.iter().enumerate() {
            if Kind::of(one) == Some(Kind::Null) {
                continue;
            }
            types.push(self.member_type(owner, index, one));
        }
        let joined = types.join("|");
        match (nullable, types.len()) {
            (true, 1) => format!("{joined}?"),
            (true, _) => format!("({joined})?"),
            (false, _) => joined,
        }
    }

    /// One member of a union; an inline object becomes a class of its own.
    fn member_type(
        &mut self,
        owner: &str,
        index: usize,
        schema: &Value,
    ) -> String {
        if schema.get("properties").is_none() {
            return self.ty(owner, schema);
        }
        let first = Self::required(schema)
            .first()
            .cloned()
            .or_else(|| Self::keys(schema).first().map(|(key, _)| key.clone()));
        let suffix =
            first.map_or_else(|| index.to_string(), |key| Self::pascal(&key));
        let name = format!("{owner}{suffix}");
        self.object(&name, schema);
        name
    }

    /// A schema with a `type`, as a Pkl type with its constraints.
    fn plain(&mut self, owner: &str, schema: &Value) -> String {
        if let Some(value) = schema.get("const") {
            return Self::literal(value);
        }
        match Kind::of(schema) {
            Some(Kind::String) => Self::string(schema),
            Some(Kind::Integer) => Self::integer(schema),
            Some(Kind::Number) => Self::number(schema),
            Some(Kind::Boolean) => String::from("Boolean"),
            Some(Kind::Array) => self.array(owner, schema),
            Some(Kind::Object) => self.mapping(owner, schema),
            Some(Kind::Null) | None => String::from("Any"),
        }
    }

    /// A constant as a Pkl type.
    fn literal(value: &Value) -> String {
        match value {
            Value::String(text) => format!("{text:?}"),
            Value::Bool(flag) => format!("Boolean(this == {flag})"),
            other => format!("Number(this == {other})"),
        }
    }

    /// A string, with its pattern.
    fn string(schema: &Value) -> String {
        match schema.get("pattern").and_then(Value::as_str) {
            Some(pattern) => format!("String(matches(Regex(#\"{pattern}\"#)))"),
            None => String::from("String"),
        }
    }

    /// A whole number, with its bounds.
    fn integer(schema: &Value) -> String {
        let (full_low, full_high, alias) = Format::of(schema).range();
        let low = schema
            .get("minimum")
            .and_then(Value::as_i64)
            .unwrap_or(full_low);
        let high = schema
            .get("maximum")
            .and_then(Value::as_i64)
            .unwrap_or(full_high);
        if (low, high) == (full_low, full_high) {
            return alias.to_owned();
        }
        match (
            schema.get("minimum").is_some(),
            schema.get("maximum").is_some(),
        ) {
            (_, true) => format!("Int(isBetween({low}, {high}))"),
            _ => format!("Int(this >= {low})"),
        }
    }

    /// A number, above zero when the schema says so.
    fn number(schema: &Value) -> String {
        match schema.get("exclusiveMinimum").and_then(Value::as_f64) {
            Some(low) => format!("Number(this > {low})"),
            None => String::from("Number"),
        }
    }

    /// A list, not empty when the schema says so.
    fn array(&mut self, owner: &str, schema: &Value) -> String {
        let item = schema
            .get("items")
            .map_or_else(|| String::from("Any"), |one| self.ty(owner, one));
        let item = if item.contains('|') {
            format!("({item})")
        } else {
            item
        };
        match schema.get("minItems").and_then(Value::as_u64) {
            Some(least) if least > 0 => format!("Listing<{item}>(!isEmpty)"),
            _ => format!("Listing<{item}>"),
        }
    }

    /// A map from names to values.
    fn mapping(&mut self, owner: &str, schema: &Value) -> String {
        let value = schema
            .get("additionalProperties")
            .filter(|one| one.is_object())
            .map_or_else(|| String::from("Any"), |one| self.ty(owner, one));
        format!("Mapping<String, {value}>")
    }
}

/// The package's version, from the crate's.
const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Pkl that checks names against other keys, which JSON Schema can't.
const CROSS_KEY: &str = r"
local builtinHosts: Set<String> = Set(BUILTIN)

local function known(name: String): Boolean =
  builtinHosts.contains(name) || (capabilities?.containsKey(name) ?? false)

local function all(names: Listing<String>?): List<String> =
  names?.toList() ?? List()
";

impl Pkl<'_> {
    /// The type of a module property, with the checks across keys.
    fn module_type(key: &str, ty: String) -> String {
        match Checked::of(key) {
            Checked::Pools => format!(
                "{ty}(every((_, pool) -> all(pool.has).every((name) -> known(name)) && all(pool.refuses).every((name) -> known(name))))"
            ),
            Checked::Profiles => {
                let kept = ty.replace(
                    "Listing<PoolName>",
                    "Listing<PoolName>(!isEmpty)",
                );
                let rule = "every((_, members) -> members.toList().every((name) -> pools.containsKey(name)))";
                format!("{}({rule})?", kept.trim_end_matches('?'))
            }
            Checked::Neither => ty,
        }
    }

    /// The module's own properties, from the schema's root.
    fn module_properties(&mut self, root: &Value) -> String {
        let required = Self::required(root);
        let mut text = String::new();
        for (key, schema) in Self::keys(root) {
            let needed = required.contains(&key);
            let mut prop = self.property("Config", &key, &schema, needed);
            prop.ty = Self::module_type(&key, prop.ty);
            text.push_str(&prop.render(""));
        }
        text
    }

    /// The whole module.
    fn module(mut self, root: &Value) -> String {
        let properties = self.module_properties(root);
        let aliases: String = self.aliases.iter().map(Alias::render).collect();
        let classes: String = self.classes.iter().map(Class::render).collect();
        let helpers = CROSS_KEY.replace("BUILTIN", BUILTIN_HOSTS);
        format!(
            "// Generated by `cargo run --example generate`; don't edit.\n{}module TurboShard\n{helpers}\n{properties}\noutput {{\n  renderer = new YamlRenderer {{ omitNullProperties = true }}\n}}\n\n{aliases}\n{classes}",
            Doc::of(root).lines(""),
        )
    }
}

/// The package's `PklProject`.
fn project() -> String {
    format!(
        r#"amends "pkl:Project"

package {{
  name = "turboshard"
  baseUri = "package://github.com/NephewAI/turboshard"
  version = "{VERSION}"
  packageZipUrl = "https://github.com/NephewAI/turboshard/releases/download/v\(version)/turboshard-pkl-\(version).zip"
  description = "Write turboshard's config in Pkl, checked as you write it"
  license = "MIT"
}}
"#
    )
}

fn main() -> eyre::Result<()> {
    let out = std::env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .ok_or_else(|| eyre::eyre!("usage: generate <out-dir>"))?;
    std::fs::create_dir_all(&out)?;
    let schema = serde_json::to_value(schema_for!(RawConfig))?;
    let json = serde_json::to_string_pretty(&schema)?;
    std::fs::write(out.join("turboshard.schema.json"), format!("{json}\n"))?;
    let defs = schema
        .get("$defs")
        .and_then(Value::as_object)
        .ok_or_else(|| eyre::eyre!("the schema has no definitions"))?;
    let pkl = Pkl::definitions(defs).module(&schema);
    std::fs::write(out.join("TurboShard.pkl"), pkl)?;
    std::fs::write(out.join("PklProject"), project())?;
    Ok(())
}
