//! The turbo pin the script reads from package.json.

use std::io;

use bolero::check;

use super::support::{TARGETS, TURBOS, Tamper, case, key, pick};

#[test]
fn the_pin_is_the_dev_dependency_then_the_dependency_whatever_else_names_turbo()
{
    let shapes = [
        r#"{"scripts":{"turbo":"DECOY"},"devDependencies":{"turbo":"REAL"}}"#,
        r#"{"overrides":{"turbo":"DECOY"},"dependencies":{"turbo":"REAL"}}"#,
        concat!(
            r#"{"dependencies":{"turbo":"DECOY"},"#,
            r#""devDependencies":{"turbo":"REAL"}}"#
        ),
        concat!(
            r#"{"pnpm":{"overrides":{"turbo":"DECOY"}},"#,
            r#""devDependencies":{"turbo":"REAL"}}"#
        ),
        r#"{"devDependencies":{"turbo":"REAL"},"scripts":{"turbo":"DECOY"}}"#,
    ];
    check!()
        .with_generator((0..shapes.len(), 0..TURBOS.len()))
        .exhaustive()
        .for_each(|(shape, real)| -> io::Result<()> {
            let (real, decoy) = (pick(&TURBOS, *real)?, "2.11.99");
            let text = pick(&shapes, *shape)?
                .replace("REAL", real)
                .replace("DECOY", decoy);
            let case = case(0, Tamper::Nothing, None)?;
            case.manifest(&text)?;
            let output = case.run("Linux", "X64", &[]);
            assert_eq!(output.status.code(), Some(0));
            assert_eq!(case.seen().as_deref(), Some("unset"));
            assert_eq!(case.server.hits(case.id, &key(real, TARGETS[0])), 1);
            Ok(())
        });
}

#[test]
fn a_package_json_that_is_not_json_is_one_clean_error_line() {
    let broken = ["{", "not json", "{\"devDependencies\": {\"turbo\": }}"];
    check!()
        .with_generator(0..broken.len())
        .exhaustive()
        .for_each(|index| -> io::Result<()> {
            let case = case(0, Tamper::Nothing, None)?;
            case.manifest(pick(&broken, *index)?)?;
            let output = case.run("Linux", "X64", &[]);
            let stdout = String::from_utf8_lossy(&output.stdout);
            assert_eq!(output.status.code(), Some(1));
            assert_eq!(
                stdout.trim_end(),
                "::error title=turboshard::package.json isn't valid JSON"
            );
            assert!(case.seen().is_none());
            Ok(())
        });
}
