//! Shards: a runner's units, rendered as a matrix entry.

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use indexmap::IndexMap;
use serde::Serialize;

use crate::context::{ShardIndex, TemplateContext};
use crate::error::PlanError;
use crate::matrix::{Flag, MatrixEntry, MatrixTask};
use crate::names::{CapName, EnvVar, JobGroup, Rendered, ShardName};
use crate::pool::{Pool, RenderedRunsOn, RunsOn};
use crate::prepared::Prepared;
use crate::routing::{PoolIndex, UnitIndex};
use crate::tag::Tag;
use crate::task::{Task, TaskKey};
use crate::template::{Condition, Template};
use crate::time::{Milliseconds, Seconds};
use crate::units::UnitData;

/// Environment variables with their rendered values.
type Env = BTreeMap<EnvVar, Rendered>;

/// A shard's tasks, shortest first, and their total seconds.
type Listed = (IndexMap<TaskKey, MatrixTask>, Seconds);

/// A runner's units, before it is numbered and rendered.
pub(crate) struct Draft<'p> {
    /// The pool's position.
    pub(crate) at: usize,
    /// The pool.
    pub(crate) pool: &'p Pool,
    /// The units' positions.
    pub(crate) units: Vec<usize>,
}

impl Draft<'_> {
    /// Orders drafts by pool precedence, config position, then first task.
    pub(crate) fn precedes(
        &self,
        other: &Self,
        units: &[UnitData],
    ) -> Ordering {
        let first = |draft: &Self| {
            let units = draft.units.iter().filter_map(|at| units.get(*at));
            units
                .filter_map(|unit| unit.unit.tasks.first())
                .min()
                .cloned()
        };
        let pools = self
            .pool
            .precedence(other.pool)
            .then(self.at.cmp(&other.at));
        pools.then_with(|| first(self).cmp(&first(other)))
    }
}

/// One runner of the plan.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Shard {
    /// What the workflow reads.
    #[serde(flatten)]
    pub entry: MatrixEntry,
    /// The pool it runs on.
    #[serde(skip)]
    pub pool: PoolIndex,
    /// The units on it.
    #[serde(skip)]
    pub units: Vec<UnitIndex>,
    /// The planned tasks on it, sorted by id; prerequisites run too but aren't listed.
    #[serde(skip)]
    pub planned: Vec<TaskKey>,
    /// The setup capabilities its tasks need.
    #[serde(skip)]
    pub setup: BTreeSet<CapName>,
}

/// Where a shard stands in its group.
#[derive(Clone, Copy)]
pub(crate) struct Position {
    /// Its number, from 1.
    pub(crate) index: u16,
    /// The group's shard count.
    pub(crate) total: usize,
}

impl Position {
    /// The shard's name: `linux 3/33 · trx`.
    fn name(self, group: &JobGroup, pool: &Pool) -> ShardName {
        let Self { index, total } = self;
        ShardName(format!("{group} {index}/{total} · {}", pool.name))
    }
}

/// Renders drafts as shards.
pub(crate) struct Renderer<'p, 'a> {
    /// The prepared request.
    pub(crate) prepared: &'p Prepared<'a>,
    /// The plan's units.
    pub(crate) units: &'p [UnitData],
}

impl Renderer<'_, '_> {
    /// Renders one draft at its position in its group.
    pub(crate) fn render(
        &self,
        group: &JobGroup,
        position: Position,
        draft: &Draft<'_>,
    ) -> Result<Shard, PlanError> {
        let units: Vec<&UnitData> = draft
            .units
            .iter()
            .filter_map(|at| self.units.get(*at))
            .collect();
        let setup: BTreeSet<CapName> = units
            .iter()
            .flat_map(|unit| unit.unit.setup.iter().cloned())
            .collect();
        let mut planned: Vec<TaskKey> = units
            .iter()
            .flat_map(|unit| unit.unit.tasks.iter().cloned())
            .collect();
        planned.sort();
        let entry = self.entry(group, position, draft, &units)?;
        let units = draft.units.iter().copied().map(UnitIndex).collect();
        Ok(Shard {
            entry,
            pool: PoolIndex(draft.at),
            units,
            planned,
            setup,
        })
    }

    /// The matrix entry of a draft.
    fn entry(
        &self,
        group: &JobGroup,
        position: Position,
        draft: &Draft<'_>,
        units: &[&UnitData],
    ) -> Result<MatrixEntry, PlanError> {
        let setup: BTreeSet<CapName> = units
            .iter()
            .flat_map(|unit| unit.unit.setup.iter().cloned())
            .collect();
        let request = self.prepared.request;
        let pool = draft.pool;
        let ctx = self.context(group, position, pool);
        let runs: BTreeSet<usize> = units
            .iter()
            .flat_map(|unit| unit.runs.iter().copied())
            .collect();
        let (tasks, seconds) = self.tasks(&runs, &ctx)?;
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
            needs: self.needs(&setup),
            has: pool.has.iter().map(|cap| (cap.clone(), Flag::On)).collect(),
            env: Self::render_all(request.env.iter(), &ctx)?,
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

    /// Renders named templates.
    fn render_all<'t>(
        templates: impl Iterator<Item = (&'t EnvVar, &'t Template)>,
        ctx: &TemplateContext<'_>,
    ) -> Result<Env, PlanError> {
        let mut rendered = BTreeMap::new();
        for (name, template) in templates {
            rendered.insert(name.clone(), template.render(ctx)?);
        }
        Ok(rendered)
    }

    /// The shard's tasks, shortest first, and their total seconds.
    fn tasks(
        &self,
        runs: &BTreeSet<usize>,
        ctx: &TemplateContext<'_>,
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
        let mut tasks = IndexMap::new();
        for node in nodes {
            let task = MatrixTask {
                seconds: Seconds::from(node.weight.duration),
                hash: node.task.hash.clone(),
                env: self.overlay_env(node.id, node.task, ctx)?,
            };
            tasks.insert(node.id.clone(), task);
        }
        Ok((tasks, Seconds::from(total)))
    }

    /// The environment the task's `env:` overlays set, for this shard.
    fn overlay_env(
        &self,
        id: &TaskKey,
        task: &Task,
        ctx: &TemplateContext<'_>,
    ) -> Result<Env, PlanError> {
        let mut env = BTreeMap::new();
        let overlays = &self.prepared.request.overlays;
        let tags = task.all_tags();
        let named = tags.filter_map(|tag| match tag {
            Tag::Env(name) => overlays.get(name),
            _ => None,
        });
        for overlay in named.filter(|overlay| !overlay.except.contains(id)) {
            let applies = match &overlay.when {
                Some(when) => when.render(ctx)?.condition(),
                None => Condition::Applies,
            };
            if applies == Condition::Applies {
                env.extend(Self::render_all(overlay.set.iter(), ctx)?);
            }
        }
        Ok(env)
    }
}
