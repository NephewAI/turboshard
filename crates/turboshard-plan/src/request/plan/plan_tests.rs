//! Property tests for whole plans, over generated graphs, pools and caches.

mod defer;
mod errors;
mod explained;
mod filters;
mod joins;
mod limits;
mod matrices;
mod overlays;
mod pins;
mod plain;
mod plan_builders;
mod render;
mod rule_hosts;
mod rule_weights;
mod runners;
mod selection;
mod shards;
mod totals;
mod units;
mod wire;

use super::*;
use crate::rules::units::SamePackage;
use crate::shards::unit::ShardUnit;
use crate::tasks::explanation::PlanStep;
use crate::*;
