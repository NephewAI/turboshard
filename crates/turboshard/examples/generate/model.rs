//! What a Pkl module is made of.

use super::doc::DocComment;
use super::pkl::PklRenderer;

/// One property of a Pkl class.
pub(super) struct PklProperty {
    /// The key as written in the config.
    pub(super) key: String,
    /// What it means.
    pub(super) doc: DocComment,
    /// Its Pkl type.
    pub(super) ty: String,
    /// What it starts as, when the schema says it must be something.
    pub(super) default: Option<String>,
}

/// A Pkl class.
pub(super) struct PklClass {
    /// Its name.
    pub(super) name: String,
    /// What it means.
    pub(super) doc: DocComment,
    /// Its properties.
    pub(super) props: Vec<PklProperty>,
}

/// A Pkl typealias, with its constraint.
pub(super) struct PklAlias {
    /// Its name.
    pub(super) name: String,
    /// What it means.
    pub(super) doc: DocComment,
    /// The type it names.
    pub(super) ty: String,
}

impl PklProperty {
    /// The property at an indent: two spaces in a class, none in the module.
    pub(super) fn render_property(&self, indent: &str) -> String {
        let name = PklRenderer::quote_member(&self.key);
        let default = self
            .default
            .as_ref()
            .map_or_else(String::new, |value| format!(" = {value}"));
        format!(
            "{}{indent}{name}: {}{default}\n",
            self.doc.render_doc_lines(indent),
            self.ty
        )
    }
}

impl PklClass {
    /// The class as Pkl.
    pub(super) fn render_class(&self) -> String {
        let props: String = self
            .props
            .iter()
            .map(|prop| prop.render_property("  "))
            .collect();
        format!(
            "{}class {} {{\n{props}}}\n",
            self.doc.render_doc_lines(""),
            self.name
        )
    }
}

impl PklAlias {
    /// The alias as Pkl.
    pub(super) fn render_alias(&self) -> String {
        format!(
            "{}typealias {} = {}\n",
            self.doc.render_doc_lines(""),
            self.name,
            self.ty
        )
    }
}

impl PklProperty {
    /// Widens the type to take what `other`, the same key another way, takes.
    pub(super) fn widen_type_with(&mut self, other: &Self) {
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
