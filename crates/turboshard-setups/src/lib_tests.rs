//! This module holds the tests of setups: scenarios with real actions as
//! `rstest` case tables, and the properties of its pure parts.

mod background;
mod checks;
mod contexts;
mod contract;
mod fetch;
pub(crate) mod helpers;
mod holds;
mod hooks;
mod local;
mod logs;
mod metadata;
mod order;
mod outputs;
mod posts;
mod protocol;
mod remote;
mod steps;
