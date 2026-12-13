//! Overlays that `vars` select, the pools that tags pin and the env tasks get.

use rstest::rstest;
use turboshard_plan::EnvVar;

use super::helpers::plan_workspaces::{CHAIN, PlanCase, PlanSetup};

const TURBO_JSON: &str = r#"{"tasks":{
  "build":{"dependsOn":["^build"],"inputs":["src/**","package.json"],
    "outputs":["out/**"],"passThroughEnv":["LEVEL","MODE","POOL"],
    "tags":["env:strict","pool:small"]},
  "test":{"inputs":["src/**","package.json"],
    "outputs":["out/**"],"passThroughEnv":["LEVEL","MODE","POOL"],
    "tags":["env:always","pool:big"]}
}}"#;

fn overlay_config(case: &PlanCase) -> String {
    format!(
        "tasks: [build, test]
max: 3
env:
  POOL: \"{{pool}}\"
overlays:
  strict:
    when: \"{{strict}}\"
    except: [\"c{}-p0#build\"]
    set:
      LEVEL: \"strict-{{pool}}\"
  always:
    set:
      MODE: ci
pools:
  small: {{ runs-on: ubuntu-latest, priority: 10 }}
  big: {{ runs-on: ubuntu-latest, priority: 100 }}
",
        case.id
    )
}

type Planned = (
    &'static str,
    &'static str,
    Option<&'static str>,
    Option<&'static str>,
);

#[rstest]
#[case::strict_selected(
    "strict=true",
    &[
        ("p0#build", "small", None, None),
        ("p1#build", "small", Some("strict-small"), None),
        ("p2#build", "small", Some("strict-small"), None),
        ("p0#test", "big", None, Some("ci")),
        ("p2#test", "big", None, Some("ci")),
    ]
)]
#[case::strict_unselected(
    "strict=false",
    &[
        ("p0#build", "small", None, None),
        ("p1#build", "small", None, None),
        ("p2#build", "small", None, None),
        ("p0#test", "big", None, Some("ci")),
        ("p2#test", "big", None, Some("ci")),
    ]
)]
fn vars_select_the_overlays_that_set_each_tasks_env_and_tags_pin_its_pool(
    #[case] vars: &str,
    #[case] expected: &[Planned],
) {
    let case = PlanCase::open(&CHAIN);
    case.write("turbo.json", TURBO_JSON);
    case.write(".github/turboshard.yml", &overlay_config(&case));
    let setup = PlanSetup::for_run(1).with_input("vars", vars);
    let prefix = format!("c{}-", case.id);
    let mut planned: Vec<_> = case
        .plan(&setup)
        .entries()
        .iter()
        .flat_map(|entry| {
            entry.tasks.iter().map(|task| {
                let read = |name: &str| {
                    task.env.get(&EnvVar::from(name)).map(ToString::to_string)
                };
                (
                    task.id.to_string().replace(&prefix, ""),
                    entry.pool.to_string(),
                    read("LEVEL"),
                    read("MODE"),
                )
            })
        })
        .collect();
    planned.sort();
    let mut expected: Vec<_> = expected
        .iter()
        .map(|(id, pool, level, mode)| {
            (
                (*id).to_owned(),
                (*pool).to_owned(),
                level.map(str::to_owned),
                mode.map(str::to_owned),
            )
        })
        .collect();
    expected.sort();
    assert_eq!(planned, expected);
}
