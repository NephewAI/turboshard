//! Running a setup's steps: scripts, actions, and what they leave behind.

mod composite;
mod frame;
mod info;
mod posts;
mod run;
mod script;
mod settled;
mod shared;
mod steps;
mod uses;

use crate::names::InputName;
use std::collections::BTreeMap;

pub(crate) use frame::{SetupStep, StepFrame};
pub(crate) use info::ActionInfo;
pub(crate) use posts::QueuedPost;
pub(crate) use run::SetupRun;
pub(crate) use shared::SharedSetupState;

use crate::protocol::EntryName;

/// An action's inputs by name.
pub(crate) type ActionInputs = BTreeMap<InputName, String>;

/// What a step or action wrote to its outputs.
pub(crate) type StepOutputs = BTreeMap<EntryName, String>;
