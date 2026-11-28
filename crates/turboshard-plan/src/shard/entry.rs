//! The matrix entry of a draft.

use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;

use super::draft::{Draft, Position};
use super::env::EnvRenderer;
use super::members::Members;
use super::render::Renderer;
use crate::context::{ShardIndex, TemplateContext};
use crate::error::PlanError;
use crate::matrix::{Flag, MatrixEntry, MatrixTask};
use crate::names::{CapName, JobGroup};
use crate::pool::{Pool, RenderedRunsOn, RunsOn};
use crate::task::TaskKey;
use crate::time::{Milliseconds, Seconds};

/// A shard's tasks, shortest first, and their total seconds.
type Listed = (IndexMap<TaskKey, MatrixTask>, Seconds);

impl Renderer<'_, '_> {
    /// The matrix entry of a draft.
    pub(super) fn entry(
        &self,
        group: &JobGroup,
        position: Position,
        draft: &Draft<'_>,
        members: &Members<'_>,
    ) -> Result<MatrixEntry, PlanError> {
        let request = self.prepared.request;
        let pool = draft.pool;
        let ctx = self.context(group, position, pool);
        let env = EnvRenderer {
            overlays: &request.overlays,
            ctx: &ctx,
        };
        let (tasks, seconds) = self.tasks(&members.runs(), &env)?;
        Ok(MatrixEntry {
            name: position.name(group, pool),
            group: group.clone(),
            index: ctx.index,
            pool: pool.name.clone(),
            runs_on: Self::runs_on(pool, &ctx)?,
            cpus: pool.shard.cpus,
            ram: pool.shard.ram(),
            concurrency: pool.shard.concurrency,
            workers: pool.shard.workers(),
            seconds,
            needs: self.needs(&members.setup()),
            has: pool.has.iter().map(|cap| (cap.clone(), Flag::On)).collect(),
            env: env.all(request.env.iter())?,
            tasks,
        })
    }

    /// What a template can name for this shard.
    fn context<'c>(
        &'c self,
        group: &'c JobGroup,
        position: Position,
        pool: &'c Pool,
    ) -> TemplateContext<'c> {
        let request = self.prepared.request;
        TemplateContext {
            run: &request.run,
            vars: &request.vars,
            group,
            pool: &pool.name,
            index: ShardIndex(position.index),
            profile: &pool.shard,
        }
    }

    /// A flag for every setup capability: whether the shard needs it.
    fn needs(&self, setup: &BTreeSet<CapName>) -> BTreeMap<CapName, Flag> {
        let setups = self.prepared.request.capabilities.setups();
        setups
            .map(|(name, _)| (name.clone(), Flag::from(setup.contains(name))))
            .collect()
    }

    /// The pool's `runs-on`, with a label template filled in.
    fn runs_on(
        pool: &Pool,
        ctx: &TemplateContext<'_>,
    ) -> Result<RenderedRunsOn, PlanError> {
        Ok(match &pool.runs_on {
            RunsOn::Label(template) => {
                RenderedRunsOn::Label(template.render(ctx)?)
            }
            RunsOn::Labels(labels) => RenderedRunsOn::Labels(labels.clone()),
            RunsOn::Group { group, labels } => RenderedRunsOn::Group {
                group: group.clone(),
                labels: labels.clone(),
            },
        })
    }

    /// The shard's tasks, shortest first, and their total seconds.
    fn tasks(
        &self,
        runs: &BTreeSet<usize>,
        env: &EnvRenderer<'_, '_>,
    ) -> Result<Listed, PlanError> {
        let nodes = runs.iter().filter_map(|at| self.prepared.graph.node(*at));
        let mut nodes: Vec<_> = nodes.collect();
        nodes.sort_by(|a, b| {
            a.weight
                .duration
                .cmp(&b.weight.duration)
                .then_with(|| a.id.cmp(b.id))
        });
        let total: Milliseconds =
            nodes.iter().map(|node| node.weight.duration).sum();
        let tasks = nodes.into_iter().map(|node| {
            let task = MatrixTask {
                seconds: Seconds::from(node.weight.duration),
                hash: node.task.hash.clone(),
                env: env.overlaid(node.id, node.task)?,
            };
            Ok((node.id.clone(), task))
        });
        Ok((
            tasks.collect::<Result<_, PlanError>>()?,
            Seconds::from(total),
        ))
    }
}
