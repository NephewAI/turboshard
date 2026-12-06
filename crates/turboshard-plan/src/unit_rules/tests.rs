//! Properties of the unit rules.

use bolero::check;

use super::*;

#[test]
fn the_unit_rules_serialize_back_to_themselves() {
    check!().with_type::<UnitRules>().for_each(|units| {
        let json = serde_json::to_string(units).unwrap_or_default();
        assert_eq!(
            serde_json::from_str::<UnitRules>(&json).ok().as_ref(),
            Some(units)
        );
    });
}

#[test]
fn same_package_reads_a_bool_and_writes_one() {
    check!().with_type::<bool>().for_each(|joined| {
        let rule = SamePackage::from(*joined);
        assert_eq!(bool::from(rule), *joined);
        assert_eq!(rule == SamePackage::Join, *joined);
        let json = serde_json::json!({ "same-package": joined });
        assert_eq!(
            serde_json::from_value::<UnitRules>(json)
                .map(|u| u.same_package)
                .ok(),
            Some(rule)
        );
    });
}

#[test]
fn a_missing_key_takes_its_default_and_an_unknown_key_fails() {
    check!().with_type::<u32>().for_each(|seconds| {
        let json =
            serde_json::json!({ "shared-prerequisite-seconds": seconds });
        let units =
            serde_json::from_value::<UnitRules>(json).unwrap_or_default();
        let seconds = Duration::from_secs(u64::from(*seconds));
        assert_eq!(units.shared_prerequisite_seconds, seconds);
        assert_eq!(units.same_package, UnitRules::default().same_package);
        assert!(
            serde_json::from_value::<UnitRules>(
                serde_json::json!({ "same-pakage": true })
            )
            .is_err()
        );
    });
}
