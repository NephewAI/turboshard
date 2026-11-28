//! Definitions written as classes and aliases.

use serde_json::{Map, Value};

use super::doc::Doc;
use super::exclusive::Exclusive;
use super::model::{Alias, Class, Property};
use super::shape::Shape;

/// Renders the schema's definitions as Pkl.
pub(super) struct Pkl<'a> {
    /// The schema's `$defs`.
    pub(super) defs: &'a Map<String, Value>,
    /// Classes written so far.
    pub(super) classes: Vec<Class>,
    /// Aliases written so far.
    pub(super) aliases: Vec<Alias>,
}

impl<'a> Pkl<'a> {
    /// Writes every definition.
    pub(super) fn definitions(defs: &'a Map<String, Value>) -> Self {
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
    pub(super) fn definition(&mut self, name: &str, schema: &Value) {
        if Shape::is_object(schema) {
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

    /// Writes an object as a class, and an alias too if it has variants.
    pub(super) fn object(&mut self, name: &str, schema: &Value) {
        let shape = Shape::of(schema);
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
        let rule = Exclusive::new(&shape, &props).rule();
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

    /// A class's properties: base keys, then each variant's keys not yet seen.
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
                let prop = self.property(owner, key, value, false);
                match props.iter_mut().find(|have| have.key == *key) {
                    Some(have) => have.also(&prop),
                    None => props.push(prop),
                }
            }
        }
        props
    }

    /// One property of a class: optional unless required.
    pub(super) fn property(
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
