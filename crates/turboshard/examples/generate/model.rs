//! What a Pkl module is made of.

use super::doc::Doc;
use super::pkl::Pkl;

/// One property of a Pkl class.
pub(super) struct Property {
    /// The key as written in the config.
    pub(super) key: String,
    /// What it means.
    pub(super) doc: Doc,
    /// Its Pkl type.
    pub(super) ty: String,
    /// What it starts as, when the schema says it must be something.
    pub(super) default: Option<String>,
}

/// A Pkl class.
pub(super) struct Class {
    /// Its name.
    pub(super) name: String,
    /// What it means.
    pub(super) doc: Doc,
    /// Its properties.
    pub(super) props: Vec<Property>,
}

/// A Pkl typealias, with its constraint.
pub(super) struct Alias {
    /// Its name.
    pub(super) name: String,
    /// What it means.
    pub(super) doc: Doc,
    /// The type it names.
    pub(super) ty: String,
}

impl Property {
    /// The property at an indent: two spaces in a class, none in the module.
    pub(super) fn render(&self, indent: &str) -> String {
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
    pub(super) fn render(&self) -> String {
        let props: String =
            self.props.iter().map(|prop| prop.render("  ")).collect();
        format!("{}class {} {{\n{props}}}\n", self.doc.lines(""), self.name)
    }
}

impl Alias {
    /// The alias as Pkl.
    pub(super) fn render(&self) -> String {
        format!(
            "{}typealias {} = {}\n",
            self.doc.lines(""),
            self.name,
            self.ty
        )
    }
}

impl Property {
    /// Widens the type to take what `other`, the same key in another way, takes.
    pub(super) fn also(&mut self, other: &Self) {
        let ways = |ty: &str| -> Vec<String> {
            let bare = ty.trim_end_matches('?');
            let bare = bare
                .strip_prefix('(')
                .and_then(|inner| inner.strip_suffix(')'))
                .unwrap_or(bare);
            bare.split('|').map(str::to_owned).collect()
        };
        let mut all = ways(&self.ty);
        let fresh: Vec<String> = ways(&other.ty)
            .into_iter()
            .filter(|way| !all.contains(way))
            .collect();
        if !fresh.is_empty() {
            all.extend(fresh);
            self.ty = format!("({})?", all.join("|"));
        }
    }
}
