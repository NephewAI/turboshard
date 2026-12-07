//! Running a setup's steps: scripts, actions, and what they leave behind.

mod action;
mod composite;
pub(crate) mod dir;
pub(crate) mod files;
mod frame;
pub(crate) mod log;
pub(crate) mod node;
mod queued;
pub(crate) mod record;
pub(crate) mod scope;
mod script;
mod settled;
mod setup;
mod shared;
pub(crate) mod shell;
pub(crate) mod spec;
mod steps;
mod uses;

use std::collections::BTreeMap;
use turboshard_config::StepInput;

pub(crate) use action::ActionInfo;
pub(crate) use frame::{SetupStep, StepFrame};
pub(crate) use queued::QueuedPost;
pub(crate) use setup::SetupRun;
pub(crate) use shared::SharedSetupState;

use crate::protocol::EntryName;

/// An action's inputs by name.
pub(crate) type ActionInputs = BTreeMap<StepInput, String>;

/// What a step or action wrote to its outputs.
pub(crate) type StepOutputs = BTreeMap<EntryName, String>;
