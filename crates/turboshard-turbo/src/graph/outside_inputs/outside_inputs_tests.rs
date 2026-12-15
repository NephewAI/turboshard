//! Property tests for the patterns of the inputs that leave a package.

use bolero::check;
use bolero_generator::{TypeGenerator, produce};

use super::*;

/// A directory or file name of a generated glob.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Word {
    A,
    B,
}

impl Word {
    fn as_text(self) -> &'static str {
        match self {
            Self::A => "a",
            Self::B => "b",
        }
    }
}

/// The last segment of a generated glob, which is not a plain name.
#[derive(Debug, Clone, Copy, TypeGenerator)]
enum Tail {
    Star,
    Deep,
    Braces,
}

impl Tail {
    fn as_text(self) -> &'static str {
        match self {
            Self::Star => "*.ts",
            Self::Deep => "**",
            Self::Braces => "{a,b}",
        }
    }
}

/// A glob in a package at `dir` that starts with `ups` segments of `..`, or
/// with `$TURBO_ROOT$` when `rooted`.
#[derive(Debug, Clone, TypeGenerator)]
struct OutsideGlob {
    #[generator(produce::<Vec<_>>().with().len(0usize..=3))]
    dir: Vec<Word>,
    ups: u8,
    rooted: bool,
    #[generator(produce::<Vec<_>>().with().len(0usize..=2))]
    names: Vec<Word>,
    tail: Option<Tail>,
}

impl OutsideGlob {
    /// Returns the directory as the text that the task's package has.
    fn write_dir(&self) -> String {
        let words: Vec<&str> = self.dir.iter().map(|w| w.as_text()).collect();
        words.join("/")
    }

    /// Returns the glob as `inputs` writes it.
    fn write_glob(&self) -> String {
        let anchor = if self.rooted {
            vec!["$TURBO_ROOT$"]
        } else {
            vec![".."; self.ups_taken()]
        };
        let names = self.names.iter().map(|w| w.as_text());
        let tail = self.tail.map(Tail::as_text);
        let parts: Vec<&str> =
            anchor.into_iter().chain(names).chain(tail).collect();
        let glob = parts.join("/");
        if glob.ends_with("$TURBO_ROOT$") {
            format!("{glob}/")
        } else {
            glob
        }
    }

    /// Returns how many `..` the glob uses: at least one, and no more than the
    /// directory is deep, which keeps it in the repository.
    fn ups_taken(&self) -> usize {
        let kinds = self.dir.len().saturating_add(1);
        usize::from(self.ups).checked_rem(kinds).unwrap_or_default()
    }

    /// Returns the pattern the glob should give, or `None` when it stays in the
    /// package or leaves the repository.
    fn expect_pattern(&self) -> Option<String> {
        let up = self.ups_taken();
        let kept = if self.rooted {
            0
        } else {
            self.dir.len().checked_sub(up)?
        };
        let leaves = self.rooted || up > 0;
        let names = self.dir.iter().take(kept).chain(&self.names);
        let names: Vec<&str> = names.map(|w| w.as_text()).collect();
        let pattern = match (names.is_empty(), self.tail) {
            (true, None | Some(Tail::Braces)) => "/*".to_owned(),
            (true, Some(tail)) => format!("/{}", tail.as_text()),
            (false, None) => format!("/{}", names.join("/")),
            (false, Some(_)) => format!("/{}/", names.join("/")),
        };
        leaves.then_some(pattern)
    }
}

/// Lists the patterns of one glob in a package at `dir`.
fn list_for(dir: &str, glob: &str) -> Vec<String> {
    let inputs = TaskInputs::new(vec![glob.to_owned()]);
    let found = PackageInputs {
        dir,
        inputs: &inputs,
    };
    let patterns = found.list_outside_patterns();
    patterns
        .iter()
        .map(|each| each.as_str().to_owned())
        .collect()
}

#[test]
fn a_glob_that_leaves_the_package_gives_its_leading_directories() {
    check!().with_type::<OutsideGlob>().for_each(|case| {
        let found = list_for(&case.write_dir(), &case.write_glob());
        let wanted: Vec<String> = case.expect_pattern().into_iter().collect();
        assert_eq!(found, wanted, "{}", case.write_glob());
    });
}

#[test]
fn a_glob_inside_the_package_and_an_exclusion_give_nothing() {
    check!()
        .with_type::<(Vec<Word>, Vec<Word>, Option<Tail>, bool)>()
        .for_each(|(dir, names, tail, excluded)| {
            let dir: Vec<&str> = dir.iter().map(|w| w.as_text()).collect();
            let names = names.iter().map(|w| w.as_text());
            let parts: Vec<&str> =
                names.chain(tail.map(Tail::as_text)).collect();
            let glob = format!(
                "{}{}",
                if *excluded { "!../" } else { "" },
                parts.join("/")
            );
            assert!(list_for(&dir.join("/"), &glob).is_empty());
        });
}

#[test]
fn a_glob_that_climbs_above_the_repository_gives_nothing() {
    check!()
        .with_type::<(Vec<Word>, u8)>()
        .for_each(|(dir, more)| {
            let dir: Vec<&str> = dir.iter().map(|w| w.as_text()).collect();
            let ups = dir
                .len()
                .saturating_add(1)
                .saturating_add(usize::from(*more));
            let glob = format!("{}x/**", "../".repeat(ups));
            assert!(list_for(&dir.join("/"), &glob).is_empty());
        });
}

#[test]
fn the_patterns_repeat_nothing_and_are_sorted() {
    check!().with_type::<(Vec<OutsideGlob>, bool)>().for_each(
        |(cases, doubled)| {
            let dir = cases.first().map(OutsideGlob::write_dir);
            let dir = dir.unwrap_or_default();
            let mut globs: Vec<String> =
                cases.iter().map(OutsideGlob::write_glob).collect();
            if *doubled {
                globs.extend(globs.clone());
            }
            let inputs = TaskInputs::new(globs);
            let found = PackageInputs {
                dir: &dir,
                inputs: &inputs,
            };
            let texts: Vec<String> = found
                .list_outside_patterns()
                .iter()
                .map(|each| each.as_str().to_owned())
                .collect();
            let mut sorted = texts.clone();
            sorted.sort();
            sorted.dedup();
            assert_eq!(texts, sorted);
        },
    );
}
