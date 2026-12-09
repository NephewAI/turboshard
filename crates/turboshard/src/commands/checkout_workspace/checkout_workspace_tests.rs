//! Making the scratch directory of a checkout workspace.

use super::CheckoutWorkspace;
use crate::environment::ProcessEnvironment;
use crate::lib_tests::helpers::hosted_step_variables;

#[test]
fn a_scratch_directory_that_cannot_be_made_is_named_in_the_error() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join("file");
    std::fs::write(&file, "x").unwrap();
    let temp = file.join("tmp").display().to_string();
    let pairs = hosted_step_variables([("RUNNER_TEMP".to_owned(), temp)]);
    let environment = ProcessEnvironment::from_pairs(pairs).unwrap();
    let error = CheckoutWorkspace::try_from(&environment).unwrap_err();
    let said = error.to_string();
    assert!(
        said.contains("couldn't make the scratch directory"),
        "{said}"
    );
}
