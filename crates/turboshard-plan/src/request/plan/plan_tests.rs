//! Property tests for whole plans, over generated graphs, pools and caches.

mod defer;
mod errors;
mod explained;
mod helpers;
mod ios;
mod joins;
mod pins;
mod plain;
mod render;
mod rules;
mod runners;
mod selection;
mod shards;
mod totals;
mod traced;
mod units;
mod wire;

use super::*;
use crate::rules::units::SamePackage;
use crate::shards::unit::ShardUnit;
use crate::tasks::explanation::PlanStep;
use crate::*;
