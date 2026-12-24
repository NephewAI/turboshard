//! The pull request that a merge queue branch names.

use bolero::check;

use super::*;

#[test]
fn a_queue_branch_names_its_pull_request() {
    check!().with_type::<u64>().for_each(|number| {
        for base in ["main", "team/main"] {
            let entry = format!("gh-readonly-queue/{base}/pr-{number}-d84d1c");
            let read = PullNumber::from_queue_branch(&entry);
            assert_eq!(read, Some(PullNumber(*number)));
        }
        for other in ["feature", "fix/12-d84d1c", "fix/pr-12", "fix/pr-a-b"] {
            assert_eq!(PullNumber::from_queue_branch(other), None);
        }
    });
}
