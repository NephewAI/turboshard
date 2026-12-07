//! Properties of how the settings read `TURBO_SCM_BASE`.

use bolero::check;

use crate::settings::TurboSettings;

#[test]
fn the_scm_base_is_the_variable_unless_it_is_empty() {
    check!().with_type::<Option<String>>().for_each(|value| {
        let pairs = value
            .iter()
            .map(|base| (String::from("TURBO_SCM_BASE"), base.clone()));
        let settings: TurboSettings = pairs.collect();
        let expected = value.as_deref().filter(|base| !base.is_empty());
        assert_eq!(settings.scm_base(), expected);
    });
}
