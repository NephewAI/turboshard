//! Running a setup's steps: scripts, actions, and what they leave behind.

mod composite;
mod frame;
mod info;
mod run;
mod script;
mod settled;
mod shared;
mod steps;
mod uses;

use std::collections::BTreeMap;

pub(crate) use frame::{Frame, Step};
pub(crate) use info::ActionInfo;
pub(crate) use run::Run;
pub(crate) use shared::Shared;

use crate::actions::protocol::{EntryName, EntryValue};
use crate::environment::{InputName, InputValue};

/// An action's inputs by name.
pub(crate) type Inputs = BTreeMap<InputName, InputValue>;

/// What a step or action wrote to its outputs.
pub(crate) type Outputs = BTreeMap<EntryName, EntryValue>;
