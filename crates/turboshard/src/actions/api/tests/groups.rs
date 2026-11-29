//! A group name that an enterprise group shares.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde_json::Value;

use super::support::{self, Block, Case, Example, Failure};

/// Which of two groups of one name comes first in the listing.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum GroupOrder {
    /// The organization's own group, then the inherited one.
    OwnFirst,
    /// The inherited enterprise group, then the organization's own.
    InheritedFirst,
}

impl GroupOrder {
    /// An organization's group listing entry.
    fn example_group(id: u8, inherited: bool) -> Value {
        let groups = Example::first(support::RUNNER_GROUPS, "runner_groups");
        let fields = [
            ("id", Value::from(id)),
            ("name", Value::from("shared")),
            ("inherited", Value::from(inherited)),
        ];
        Example::with(groups, fields)
    }

    /// Reads the runners of group `shared`, which two groups are named.
    async fn check_group_runners(self) -> Result<(), Failure> {
        let case = Case::open()?;
        let (own, inherited) = (
            Self::example_group(10, false),
            Self::example_group(20, true),
        );
        let groups = match self {
            Self::OwnFirst => [own, inherited],
            Self::InheritedFirst => [inherited, own],
        };
        let listing = Example::list("runner_groups", &groups, 2);
        case.serve(&case.org("/actions/runner-groups"), listing)
            .await;
        for (id, name) in [(10, "own"), (20, "inherited")] {
            let runners =
                Example::list("runners", &[Example::runner(1, name)], 1);
            let path =
                case.org(&format!("/actions/runner-groups/{id}/runners"));
            case.serve(&path, runners).await;
        }
        let github = case.github(support::TOKEN)?;
        let org = case.slug().owner;
        let group = "shared".to_owned();
        let found = github.runner_group_runners(&org, &group).await?;
        let names: Vec<_> =
            found.into_iter().map(|runner| runner.name).collect();
        assert_eq!(names, ["own"]);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_group_name_shared_with_an_enterprise_group_means_the_organizations()
{
    check!()
        .with_type::<GroupOrder>()
        .exhaustive()
        .for_each(|order| Block::on(order.check_group_runners()));
}
