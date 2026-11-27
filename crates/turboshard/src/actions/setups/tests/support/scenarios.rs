//! The scenarios the properties run, each in a fresh repository.

use std::collections::BTreeSet;
use std::io;

use super::{Defect, Numbered, PostIf, Repo};
use crate::actions::api::{GitRef, Owner, RepoName, RepoSlug};
use crate::actions::setups::fetch::Remote;
use crate::actions::setups::{PostResult, Setup, SetupPlan, ShardStatus};
use crate::readiness::Readiness;

/// The contract fixture actions with one `who`.
pub(in crate::actions::setups::tests) struct Contract {
    /// The input written into every effect.
    who: String,
}

/// A file command round trip of three values.
pub(in crate::actions::setups::tests) struct FileCommands {
    /// The values, without NULs.
    values: Vec<String>,
}

/// Post steps of every `post-if`, registered in a chain.
pub(in crate::actions::setups::tests) struct PostChain {
    /// How the shard ends.
    status: ShardStatus,
}

/// Which setups fail and which a task needs.
pub(in crate::actions::setups::tests) struct Failures {
    /// Bits of `a`, `b` and `c` that fail.
    failing: u8,
    /// Bits of `a`, `b`, `c` and `d` that are needed.
    needed: u8,
}

/// Two setups, one after the other.
pub(in crate::actions::setups::tests) struct Ordered {
    /// Whether the second reads the first's output or only comes after it.
    reads: bool,
}

impl Contract {
    /// A contract run for number `n`.
    pub(in crate::actions::setups::tests) fn new(n: u8) -> Self {
        Self {
            who: format!("who{n}"),
        }
    }

    /// The setups: both actions, and a report that reads what they left.
    fn setups(&self) -> io::Result<Vec<Setup>> {
        let who = [("who", self.who.as_str())];
        let report = "- shell: bash\n  run: |\n    echo \"CONTRACT output.composite=${{ steps.composite.outputs.result }}\"\n    echo \"CONTRACT output.js=${{ steps.js.outputs.result }}\"\n    echo \"CONTRACT path.composite=$(contract-composite)\"\n    echo \"CONTRACT path.js=$(contract-js)\"\n    echo \"CONTRACT env.composite=$CONTRACT_COMPOSITE_ENV\"\n    echo \"CONTRACT env.js=$CONTRACT_JS_ENV\"\n";
        Ok(vec![
            Setup::action(
                "composite",
                ".github/actions/contract/composite",
                &who,
            )?,
            Setup::action("js", ".github/actions/contract/js", &who)?,
            Setup::steps("report", report),
        ])
    }

    /// The `CONTRACT` lines of some output.
    fn lines(text: &str) -> BTreeSet<String> {
        let marked = text.lines().filter(|l| l.starts_with("CONTRACT "));
        marked.map(str::to_owned).collect()
    }

    /// What the main steps print, as the runner documents.
    fn main_lines(&self) -> BTreeSet<String> {
        let who = &self.who;
        [
            format!("CONTRACT main.composite who={who}"),
            format!("CONTRACT main.js who={who}"),
            format!("CONTRACT output.composite={who}-composite"),
            format!("CONTRACT output.js={who}-js"),
            "CONTRACT path.composite=composite-tool".to_owned(),
            "CONTRACT path.js=js-tool".to_owned(),
            format!("CONTRACT env.composite={who}"),
            format!("CONTRACT env.js={who}"),
        ]
        .into()
    }

    /// What the post steps print.
    fn post_lines(&self) -> BTreeSet<String> {
        let who = &self.who;
        [
            format!("CONTRACT post.composite env={who}"),
            format!("CONTRACT post.js state={who} env={who} path=true"),
        ]
        .into()
    }

    /// Runs the setups and checks every effect, then the post steps.
    pub(in crate::actions::setups::tests) async fn run(
        &self,
    ) -> io::Result<()> {
        let repo = Repo::new()?;
        repo.copy_actions("contract")?;
        let running = repo.start(self.setups()?, &["report"])?;
        let needs = Repo::caps(&["composite", "js", "report"]);
        let exports = running.wait(&needs).await.map_err(io::Error::other)?;
        let main = Self::lines(&repo.printed());
        assert_eq!(main, self.main_lines());
        assert_eq!(
            Repo::env_of(&exports, "CONTRACT_COMPOSITE_ENV"),
            Some(self.who.clone())
        );
        assert_eq!(
            Repo::env_of(&exports, "CONTRACT_JS_ENV"),
            Some(self.who.clone())
        );
        assert_eq!(exports.path.len(), 2);
        let outcomes = running.finish(ShardStatus::Success).await;
        assert!(outcomes.iter().all(|o| o.result == PostResult::Succeeded));
        let all = Self::lines(&repo.printed());
        assert_eq!(
            all.difference(&main).cloned().collect::<BTreeSet<_>>(),
            self.post_lines()
        );
        Ok(())
    }
}

impl FileCommands {
    /// Three values; NULs can't be in an environment.
    pub(in crate::actions::setups::tests) fn new(values: &[String; 3]) -> Self {
        Self {
            values: values.iter().map(|v| v.replace('\0', "")).collect(),
        }
    }

    /// The step that writes each value to output and env, then the step that reads them back.
    fn yaml() -> String {
        let write = "for i in 0 1 2; do\n  d=\"ghadelimiter_$(cat /proc/sys/kernel/random/uuid)\"\n  { echo \"v$i<<$d\"; cat \"value$i.txt\"; echo; echo \"$d\"; } >> \"$GITHUB_OUTPUT\"\n  { echo \"V$i<<$d\"; cat \"value$i.txt\"; echo; echo \"$d\"; } >> \"$GITHUB_ENV\"\ndone\n";
        let read = "for i in 0 1 2; do eval \"printf '%s' \\\"\\$X$i\\\" > got$i.txt\"; done\n";
        let env = (0..3).fold(String::new(), |mut out, n| {
            let line =
                format!("    X{n}: \"${{{{ steps.gen.outputs.v{n} }}}}\"\n");
            out.push_str(&line);
            out
        });
        format!(
            "- id: gen\n  shell: bash\n  run: |\n{}- shell: bash\n  env:\n{env}  run: |\n{}",
            Repo::indent(write),
            Repo::indent(read)
        )
    }

    /// Writes the values, runs the steps, and compares what came back.
    pub(in crate::actions::setups::tests) async fn run(
        &self,
    ) -> io::Result<()> {
        let repo = Repo::new()?;
        for (n, value) in self.values.iter().enumerate() {
            repo.write(&format!("value{n}.txt"), value)?;
        }
        let running =
            repo.start(vec![Setup::steps("gen", &Self::yaml())], &["gen"])?;
        let exports = running
            .wait(&Repo::caps(&["gen"]))
            .await
            .map_err(io::Error::other)?;
        for (n, value) in self.values.iter().enumerate() {
            assert_eq!(&repo.read(&format!("got{n}.txt")), value);
            assert_eq!(
                Repo::env_of(&exports, &format!("V{n}")).as_ref(),
                Some(value)
            );
        }
        Ok(())
    }
}

impl PostChain {
    /// A chain ending in the status picked by `pick`.
    pub(in crate::actions::setups::tests) fn new(pick: u8) -> Self {
        let statuses = [
            ShardStatus::Success,
            ShardStatus::Failure,
            ShardStatus::Cancelled,
        ];
        let status = statuses.get(usize::from(pick)).copied();
        Self {
            status: status.unwrap_or(ShardStatus::Success),
        }
    }

    /// One post setup per kind, each after the one before.
    fn setups(repo: &Repo) -> io::Result<Vec<Setup>> {
        let mut setups: Vec<Setup> = Vec::new();
        for (n, kind) in PostIf::ALL.iter().enumerate() {
            repo.write_post_action(*kind)?;
            let tag = format!("s{n}");
            let path = format!(".github/actions/post-{}", kind.name());
            let setup = Setup::action(&tag, &path, &[("tag", &tag)])?;
            let before = n.checked_sub(1).map(|m| format!("s{m}"));
            setups.push(match before {
                Some(before) => setup.after(&[&before]),
                None => setup,
            });
        }
        Ok(setups)
    }

    /// The `POST` lines the post steps should print, last registered first.
    fn expected(&self) -> Vec<String> {
        let kinds = PostIf::ALL.iter().enumerate().rev();
        let held = kinds.filter(|(_, kind)| kind.holds(self.status));
        held.map(|(n, _)| format!("POST s{n}")).collect()
    }

    /// Runs the chain, finishes with the status, and checks the order and the skips.
    pub(in crate::actions::setups::tests) async fn run(
        &self,
    ) -> io::Result<()> {
        let repo = Repo::new()?;
        let last = format!("s{}", PostIf::ALL.len().saturating_sub(1));
        let running = repo.start(Self::setups(&repo)?, &[&last])?;
        running
            .wait(&Repo::caps(&[&last]))
            .await
            .map_err(io::Error::other)?;
        let outcomes = running.finish(self.status).await;
        let printed = repo.printed();
        let ran: Vec<String> = printed
            .lines()
            .filter(|l| l.starts_with("POST "))
            .map(str::to_owned)
            .collect();
        assert_eq!(ran, self.expected());
        let skipped =
            outcomes.iter().filter(|o| o.result == PostResult::Skipped);
        assert_eq!(
            skipped.count(),
            PostIf::ALL.len().saturating_sub(ran.len())
        );
        Ok(())
    }
}

impl Failures {
    /// Which of `a`, `b`, `c` fail, and which of `a`, `b`, `c`, `d` are needed.
    pub(in crate::actions::setups::tests) fn new(
        failing: u8,
        needed: u8,
    ) -> Self {
        Self { failing, needed }
    }

    /// Whether setup `n` fails by itself; `d` never does.
    fn fails(&self, n: usize) -> bool {
        n < 3 && self.failing & (1_u8 << n) != 0
    }

    /// Whether setup `n` ends failed: by itself, or `d` after a failed `a`.
    fn broken(&self, n: usize) -> bool {
        self.fails(n) || (n == 3 && self.fails(0))
    }

    /// The setups, `d` after `a`.
    fn setups(&self) -> Vec<Setup> {
        ["a", "b", "c", "d"]
            .iter()
            .enumerate()
            .map(|(n, name)| {
                let run = if self.fails(n) { "exit 1" } else { "true" };
                let setup = Setup::steps(
                    name,
                    &format!("- shell: bash\n  run: {run}\n"),
                );
                if n == 3 { setup.after(&["a"]) } else { setup }
            })
            .collect()
    }

    /// The needed setups' names.
    fn wanted(&self) -> Vec<&'static str> {
        let names = ["a", "b", "c", "d"];
        let picked = names.iter().enumerate();
        picked
            .filter(|(n, _)| self.needed & (1_u8 << n) != 0)
            .map(|(_, name)| *name)
            .collect()
    }

    /// Waits for the needed setups and checks that the wait fails exactly when one needed is broken.
    pub(in crate::actions::setups::tests) async fn run(
        &self,
    ) -> io::Result<()> {
        let repo = Repo::new()?;
        let wanted = self.wanted();
        let running = repo.start(self.setups(), &wanted)?;
        let result = running.wait(&Repo::caps(&wanted)).await;
        let position =
            |name: &str| ["a", "b", "c", "d"].iter().position(|x| *x == name);
        let should_fail = wanted
            .iter()
            .filter_map(|name| position(name))
            .any(|n| self.broken(n));
        assert_eq!(result.is_err(), should_fail);
        if let Err(failed) = result {
            assert!(
                position(&failed.capability.0).is_some_and(|n| self.broken(n))
            );
        }
        Ok(())
    }
}

impl Ordered {
    /// A pair that reads output if `reads`, else is only after.
    pub(in crate::actions::setups::tests) fn new(pick: u8) -> Self {
        Self { reads: pick == 0 }
    }

    /// The first setup, slow, writing an output; the second, reading it or only after it.
    fn setups(&self) -> Vec<Setup> {
        let first = Setup::steps(
            "first",
            "- id: gen\n  shell: bash\n  run: |\n    sleep 0.3\n    echo \"v=ready\" >> \"$GITHUB_OUTPUT\"\n",
        );
        let reading = "- shell: bash\n  run: echo \"got=${{ steps.gen.outputs.v }}\" >> \"$GITHUB_ENV\"\n";
        let plain =
            "- shell: bash\n  run: echo \"got=ready\" >> \"$GITHUB_ENV\"\n";
        let second = if self.reads {
            Setup::steps("second", reading)
        } else {
            Setup::steps("second", plain).after(&["first"])
        };
        vec![first, second]
    }

    /// Runs both and checks that the second started after the first was ready.
    pub(in crate::actions::setups::tests) async fn run(
        &self,
    ) -> io::Result<()> {
        let repo = Repo::new()?;
        let running = repo.start(self.setups(), &["second"])?;
        let exports = running
            .wait(&Repo::caps(&["second"]))
            .await
            .map_err(io::Error::other)?;
        running.finish(ShardStatus::Success).await;
        let timings = running.timings();
        let at = |name: &str| timings.iter().find(|t| t.capability.0 == name);
        let (Some(first), Some(second)) = (at("first"), at("second")) else {
            return Err(io::Error::other("a setup never started"));
        };
        assert!(second.started >= first.ready);
        assert_eq!(Repo::env_of(&exports, "got").as_deref(), Some("ready"));
        Ok(())
    }
}

impl Defect {
    /// Checks the setups: accepted when valid, else every problem is the defect's.
    pub(in crate::actions::setups::tests) fn verify(self) -> io::Result<()> {
        let repo = Repo::new()?;
        let checked = SetupPlan::check(self.setups(&repo)?, &repo.work());
        match (self, checked) {
            (Self::Valid, Ok(_)) => Ok(()),
            (Self::Valid, Err(errors)) => Err(io::Error::other(format!(
                "rejected a valid setup: {errors}"
            ))),
            (_, Ok(_)) => Err(io::Error::other(format!("accepted {self:?}"))),
            (_, Err(errors)) => {
                assert!(!errors.0.is_empty());
                for error in &errors.0 {
                    assert!(self.explains(&error.problem), "{self:?}: {error}");
                    assert!(
                        error
                            .to_string()
                            .contains(&error.capability.to_string())
                    );
                }
                Ok(())
            }
        }
    }
}

/// Files in a zipball, unpacked and reused.
pub(in crate::actions::setups::tests) struct Unpacked;

impl Unpacked {
    /// Unpacks a zipball of `files` into the tool cache, reads each back, and ensures it again.
    pub(in crate::actions::setups::tests) async fn run(
        files: &[Numbered],
    ) -> io::Result<()> {
        let dir = tempfile::tempdir()?;
        let slug = RepoSlug {
            owner: Owner("o".into()),
            name: RepoName("r".into()),
        };
        let at = GitRef("a".repeat(40));
        let target =
            Remote::cache_dir(dir.path(), &slug.owner, &slug.name, &at);
        Remote::unpack(&super::Zips::of(files)?, &target)?;
        for (name, bytes) in super::Zips::expected(files) {
            assert_eq!(std::fs::read(target.join(&name))?, bytes);
        }
        let remote = Remote {
            slug,
            at,
            github: None,
            tool_cache: Some(dir.path()),
        };
        assert_eq!(remote.ensure().await.map_err(io::Error::other)?, target);
        Ok(())
    }
}
