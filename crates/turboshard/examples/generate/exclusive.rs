//! The constraint that exactly one variant's keys are set.

use std::collections::BTreeSet;

use super::model::PklProperty;
use super::pkl::PklRenderer;
use super::shape::{SchemaShape, ShapeVariant};

/// An object's variants, and the properties of the class written for it.
pub(super) struct VariantExclusion<'a> {
    /// The object's keys.
    shape: &'a SchemaShape,
    /// The class's properties.
    props: &'a [PklProperty],
}

impl<'a> VariantExclusion<'a> {
    /// The constraint over a shape and the properties written for it.
    pub(super) const fn new(
        shape: &'a SchemaShape,
        props: &'a [PklProperty],
    ) -> Self {
        Self { shape, props }
    }

    /// The constraint that exactly one variant's keys are set.
    pub(super) fn build_rule(&self) -> String {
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
            .map(|base| {
                format!("this.{} != null", PklRenderer::quote_member(&base.key))
            })
            .collect();
        let ways: Vec<String> = self
            .shape
            .variants
            .iter()
            .map(|variant| self.build_way(variant, &base, &needed))
            .collect();
        ways.join(" || ")
    }

    /// The constraint that one variant's keys are the only ones set.
    fn build_way(
        &self,
        variant: &ShapeVariant,
        base: &BTreeSet<&str>,
        needed: &[String],
    ) -> String {
        let own: BTreeSet<&str> =
            variant.keys.iter().map(|(key, _)| key.as_str()).collect();
        let set = variant.build_constraints();
        let unset = self
            .props
            .iter()
            .filter(|prop| {
                !own.contains(prop.key.as_str())
                    && !base.contains(prop.key.as_str())
            })
            .map(|prop| {
                format!("this.{} == null", PklRenderer::quote_member(&prop.key))
            });
        let all: Vec<String> =
            needed.iter().cloned().chain(set).chain(unset).collect();
        format!("({})", all.join(" && "))
    }
}
