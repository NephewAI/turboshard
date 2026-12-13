//! This module runs a setup's steps: scripts, actions and the files and logs
//! that they leave behind.

mod action;
pub(crate) mod background;
mod composite;
pub(crate) mod dir;
pub(crate) mod files;
mod frame;
pub(crate) mod log;
pub(crate) mod node;
mod queued;
mod ready;
pub(crate) mod record;
pub(crate) mod scope;
mod script;
mod settled;
mod setup;
mod shared;
pub(crate) mod shell;
pub(crate) mod spec;
mod steps;
mod top_outputs;
mod uses;

use std::collections::BTreeMap;
use turboshard_config::StepInput;

pub(crate) use action::ActionInfo;
pub(crate) use background::BackgroundSteps;
pub(crate) use frame::{SetupStep, StepFrame};
pub(crate) use queued::QueuedPost;
pub(crate) use setup::SetupRun;
pub(crate) use shared::SharedSetupState;

use crate::protocol::EntryName;

/// The inputs of an action, by input name.
pub(crate) type ActionInputs = BTreeMap<StepInput, String>;

/// The outputs that a step or an action wrote, by output name.
pub(crate) type StepOutputs = BTreeMap<EntryName, String>;
