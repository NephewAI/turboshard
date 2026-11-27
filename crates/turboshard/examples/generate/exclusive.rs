//! The constraint that exactly one variant's keys are set.

use std::collections::BTreeSet;

use super::model::Property;
use super::pkl::Pkl;
use super::shape::{Shape, Variant};

/// An object's variants, and the properties of the class written for it.
pub(super) struct Exclusive<'a> {
    /// The object's keys.
    shape: &'a Shape,
    /// The class's properties.
    props: &'a [Property],
}

impl<'a> Exclusive<'a> {
    /// The constraint over a shape and the properties written for it.
    pub(super) const fn new(shape: &'a Shape, props: &'a [Property]) -> Self {
        Self { shape, props }
    }

    /// The constraint that exactly one variant's keys are set.
    pub(super) fn rule(&self) -> String {
        let base: BTreeSet<&str> = self
            .shape
            .base
            .iter()
            .map(|base| base.key.as_str())
            .collect();
        let needed: Vec<String> = self
            .shape
            .base
            .iter()
            .filter(|base| base.needed)
            .map(|base| format!("{} != null", Pkl::member(&base.key)))
            .collect();
        let ways: Vec<String> = self
            .shape
            .variants
            .iter()
            .map(|variant| self.way(variant, &base, &needed))
            .collect();
        ways.join(" || ")
    }

    /// The constraint that one variant's keys are the only ones set.
    fn way(
        &self,
        variant: &Variant,
        base: &BTreeSet<&str>,
        needed: &[String],
    ) -> String {
        let own: BTreeSet<&str> =
            variant.keys.iter().map(|(key, _)| key.as_str()).collect();
        let set = variant
            .required
            .iter()
            .map(|key| format!("{} != null", Pkl::member(key)));
        let unset = self
            .props
            .iter()
            .filter(|prop| {
                !own.contains(prop.key.as_str())
                    && !base.contains(prop.key.as_str())
            })
            .map(|prop| format!("{} == null", Pkl::member(&prop.key)));
        let all: Vec<String> =
            needed.iter().cloned().chain(set).chain(unset).collect();
        format!("({})", all.join(" && "))
    }
}
