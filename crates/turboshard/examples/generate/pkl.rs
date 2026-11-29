//! Definitions written as classes and aliases.

use serde_json::{Map, Value};

use super::doc::DocComment;
use super::exclusive::VariantExclusion;
use super::model::{PklAlias, PklClass, PklProperty};
use super::shape::SchemaShape;

/// Renders the schema's definitions as Pkl.
pub(super) struct PklRenderer<'a> {
    /// The schema's `$defs`.
    pub(super) defs: &'a Map<String, Value>,
    /// Classes written so far.
    pub(super) classes: Vec<PklClass>,
    /// Aliases written so far.
    pub(super) aliases: Vec<PklAlias>,
}

impl<'a> PklRenderer<'a> {
    /// Writes every definition.
    pub(super) fn from_definitions(defs: &'a Map<String, Value>) -> Self {
        let mut pkl = Self {
            defs,
            classes: Vec::new(),
            aliases: Vec::new(),
        };
        for (name, schema) in defs {
            pkl.write_definition(name, schema);
        }
        pkl
    }

    /// One definition: a class, or an alias.
    pub(super) fn write_definition(&mut self, name: &str, schema: &Value) {
        if SchemaShape::is_object(schema) {
            self.write_object(name, schema);
        } else {
            let ty = self.render_type(name, schema);
            self.aliases.push(PklAlias {
                name: name.to_owned(),
                doc: DocComment::from_description(schema),
                ty,
            });
        }
    }

    /// Writes an object as a class, and an alias too if it has variants.
    pub(super) fn write_object(&mut self, name: &str, schema: &Value) {
        let shape = SchemaShape::from_schema(schema);
        let props = self.class_props(name, &shape);
        let doc = DocComment::from_description(schema);
        if shape.variants.is_empty() {
            self.classes.push(PklClass {
                name: name.to_owned(),
                doc,
                props,
            });
            return;
        }
        let shape_name = format!("{name}Shape");
        let rule = VariantExclusion::new(&shape, &props).build_rule();
        self.classes.push(PklClass {
            name: shape_name.clone(),
            doc: DocComment(String::new()),
            props,
        });
        self.aliases.push(PklAlias {
            name: name.to_owned(),
            doc,
            ty: format!("{shape_name}({rule})"),
        });
    }

    /// A class's properties: base keys, then each variant's keys not yet seen.
    fn class_props(
        &mut self,
        owner: &str,
        shape: &SchemaShape,
    ) -> Vec<PklProperty> {
        let mut props: Vec<PklProperty> = Vec::new();
        for base in &shape.base {
            props.push(self.build_property(
                owner,
                &base.key,
                &base.value,
                base.needed,
            ));
        }
        for variant in &shape.variants {
            for (key, value) in &variant.keys {
                let prop = self.build_property(owner, key, value, false);
                match props.iter_mut().find(|have| have.key == *key) {
                    Some(have) => have.widen_type_with(&prop),
                    None => props.push(prop),
                }
            }
        }
        props
    }

    /// One property of a class: optional unless required.
    pub(super) fn build_property(
        &mut self,
        owner: &str,
        key: &str,
        schema: &Value,
        needed: bool,
    ) -> PklProperty {
        let ty = self.render_type(
            &format!("{owner}{}", Self::to_pascal_case(key)),
            schema,
        );
        let nullable = ty.ends_with('?');
        let ty = if needed || nullable {
            ty
        } else if ty.contains('|') {
            format!("({ty})?")
        } else {
            format!("{ty}?")
        };
        let default = self.find_fixed_value(schema);
        PklProperty {
            key: key.to_owned(),
            doc: DocComment::from_description(schema),
            ty,
            default,
        }
    }
}
