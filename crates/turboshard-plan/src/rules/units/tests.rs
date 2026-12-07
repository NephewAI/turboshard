//! Property tests for the unit rules.

use bolero::check;

use super::*;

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
