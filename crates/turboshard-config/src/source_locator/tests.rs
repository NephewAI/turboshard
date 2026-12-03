use bolero::check;
use bolero_generator::TypeGenerator;

use super::{PlaceSide, SourceLocator};
use crate::tests::support::{CaseBudget, CaseCount, CaseError};
use crate::{RawConfig, SourceText, SpanIndex};

/// A config, and more keys to append to each of its paths.
#[derive(Debug, TypeGenerator)]
struct ConfigWithKeys {
    /// The config the file holds.
    raw: RawConfig,
    /// The keys that make a path the file lacks.
    extra_keys: Vec<String>,
}

impl ConfigWithKeys {
    /// A path the file lacks is placed where its nearest path is.
    fn verify_agreement(&self) -> Result<(), CaseError> {
        let file = String::from("c.yml");
        let text = SourceText::from(serde_yaml_ng::to_string(&self.raw)?);
        let spans = SpanIndex::from_yaml(&file, &text)?;
        let at = SourceLocator {
            file: &file,
            text: &text,
            spans: &spans,
        };
        let none = SpanIndex::default();
        let bare = SourceLocator { spans: &none, ..at };
        for (path, _) in spans.span_paths() {
            let deeper = self
                .extra_keys
                .iter()
                .fold(path.clone(), |built, key| built.with_key(key.as_str()));
            let place = |locator: &SourceLocator<'_>, path, side| {
                locator.place_path(path, side).to_string()
            };
            let (near, far) = (&path, &deeper);
            assert_eq!(
                place(&at, far, PlaceSide::Key),
                place(&at, near, PlaceSide::Key)
            );
            assert_eq!(place(&bare, far, PlaceSide::Value), "c.yml:1:1");
        }
        Ok(())
    }
}

/// How many cases the placing property runs.
static PLACING_CASES: CaseBudget = CaseBudget::with_cases(CaseCount::PLENTY);

#[test]
fn a_path_the_file_lacks_is_placed_at_the_nearest_path_it_has() {
    check!().with_type::<ConfigWithKeys>().for_each(|placing| {
        if !PLACING_CASES.spend_case() {
            return Ok(());
        }
        placing.verify_agreement()
    });
}
