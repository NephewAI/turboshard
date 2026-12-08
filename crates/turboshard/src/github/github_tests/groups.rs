//! A group name that an enterprise group shares.

use bolero::check;
use bolero_generator::TypeGenerator;
use serde_json::Value;

use super::helpers::mock_github::{
    self, ApiCase, Failure, block_on_case, list_labels, make_list_answer,
    make_runner_example, set_example_fields, take_first_example,
};

/// Which of two runner groups that share one name comes first in the listing.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum GroupOrder {
    /// The organization's own group comes first, then the inherited one.
    OwnFirst,
    /// The inherited enterprise group comes first, then the organization's own.
    InheritedFirst,
}

impl GroupOrder {
    /// Builds an entry of the organization's group listing.
    fn example_group(id: u8, inherited: bool) -> Value {
        let groups =
            take_first_example(mock_github::RUNNER_GROUPS, "runner_groups");
        let fields = [
            ("id", Value::from(id)),
            ("name", Value::from("shared")),
            ("inherited", Value::from(inherited)),
        ];
        set_example_fields(groups, fields)
    }

    /// Reads the runners of the group named `shared`, which two groups carry as
    /// their name.
    async fn check_group_runners(self) -> Result<(), Failure> {
        let case = ApiCase::open_case()?;
        let (own, inherited) = (
            Self::example_group(10, false),
            Self::example_group(20, true),
        );
        let groups = match self {
            Self::OwnFirst => [own, inherited],
            Self::InheritedFirst => [inherited, own],
        };
        let listing = make_list_answer("runner_groups", &groups, 2);
        case.serve_body(&case.org_path("/actions/runner-groups"), listing)
            .await;
        for (id, name) in [(10, "own"), (20, "inherited")] {
            let runners =
                make_list_answer("runners", &[make_runner_example(1, name)], 1);
            let path =
                case.org_path(&format!("/actions/runner-groups/{id}/runners"));
            case.serve_body(&path, runners).await;
        }
        let github = case.github_client(mock_github::TOKEN)?;
        let org = case.repo_slug().owner;
        let group = "shared".to_owned();
        let found = github.runner_group_runners(&org, &group).await?;
        assert_eq!(list_labels(found), ["own"]);
        Ok(())
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_group_name_shared_with_an_enterprise_group_means_the_organizations()
{
    check!()
        .with_type::<GroupOrder>()
        .exhaustive()
        .for_each(|order| block_on_case(order.check_group_runners()));
}
