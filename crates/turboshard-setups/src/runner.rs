//! Running a setup's steps: scripts, actions, and what they leave behind.

mod action_info;
mod composite_action;
mod queued_post;
mod run_steps;
mod script_step;
mod settled_step;
mod setup_run;
mod shared_setup_state;
mod step_frame;
mod uses_step;

use crate::input_name::InputName;
use std::collections::BTreeMap;

pub(crate) use action_info::ActionInfo;
pub(crate) use queued_post::QueuedPost;
pub(crate) use setup_run::SetupRun;
pub(crate) use shared_setup_state::SharedSetupState;
pub(crate) use step_frame::{SetupStep, StepFrame};

use crate::protocol::EntryName;

/// An action's inputs by name.
pub(crate) type ActionInputs = BTreeMap<InputName, String>;

/// What a step or action wrote to its outputs.
pub(crate) type StepOutputs = BTreeMap<EntryName, String>;
